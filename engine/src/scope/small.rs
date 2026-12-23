//! What is small, and what stands from tick to tick (`71-incremental`): INCR-17 to INCR-21, as far
//! as a finding rests on it: whether something stands for each element of a `for-each` (COLL-56).

use std::collections::HashSet;

use super::{COLLECTION_FINDINGS, ElementState, Role, Walk};
use crate::collection::Operation;
use crate::read::{Bracket, Item};

/// The box of the model where only a call knows which function a value names (INCR-18).
const INSTANCES: &str = "small-instances";

/// What the reading knows of where functions are called.
struct Places {
    /// The node each node stands in.
    around: Vec<Option<usize>>,
    /// For each `defop` where its name stands.
    defops: Vec<Vec<usize>>,
}

impl Walk<'_, '_> {
    /// For each `for-each` with a `:key` whose body has no state, whether something stands in it
    /// for each element.
    pub(super) fn standing(&mut self) -> Vec<bool> {
        let nodes = self.tree.nodes();
        let mut around = vec![None; nodes.len()];
        for (id, node) in nodes.iter().enumerate() {
            if let Item::Seq { children, .. } = &node.item {
                for &child in children {
                    around[child] = Some(id);
                }
            }
        }
        let mut defops = vec![Vec::new(); self.out.defops.len()];
        for (id, role) in self.out.roles.iter().enumerate() {
            match (role, &nodes[id].item) {
                (Role::Call { defop, .. }, Item::Seq { children, .. }) => {
                    defops[*defop].push(children[0]);
                }
                (Role::Bare { defop, .. }, _) => defops[*defop].push(id),
                _ => {}
            }
        }
        let places = Places { around, defops };
        let mut standing = vec![false; nodes.len()];
        for id in 0..nodes.len() {
            let Role::ForEach {
                key: Some(_), body, ..
            } = &self.out.roles[id]
            else {
                continue;
            };
            if self.out.state_of_elements[id] == ElementState::Some {
                continue;
            }
            let body = body.clone();
            let stands = self.not_small(&body).and_then(|more| match more {
                true => self.can_stand(id, &places),
                false => Ok(false),
            });
            match stands {
                Ok(stands) => standing[id] = stands,
                Err(open) => {
                    self.out.boxed.get_or_insert(open);
                    standing[id] = true;
                }
            }
        }
        standing
    }

    /// Whether something computes there that is not small on the CPU: a list that is written out,
    /// what goes over a collection, and a recursive call (INCR-17, INCR-18). What stands in a `fn`
    /// computes where the `fn` is called (INCR-20). What a name of a type or a method calls, the
    /// model does not know.
    fn not_small(&mut self, body: &[usize]) -> Result<bool, &'static str> {
        let ends = &self.out.ends;
        // What is still to be looked at, as ranges of nodes, and the bodies looked at.
        let ranges = |body: &[usize]| -> Vec<(usize, usize)> {
            body.iter().rev().map(|&k| (k, ends[k])).collect()
        };
        let mut todo = ranges(body);
        let mut seen = HashSet::new();
        let mut unknown = false;
        while let Some((id, end)) = todo.pop() {
            if id == end {
                continue;
            }
            let role = &self.out.roles[id];
            let after = match role {
                Role::Fn { .. } => ends[id],
                _ => id + 1,
            };
            todo.push((after, end));
            match role {
                role if role.is_over_a_collection() => return Ok(true),
                // What nobody knows may be a call that is not small, and the cell of a `prev` of it
                // that of a name outside.
                Role::Unknown => unknown |= self.tree.leaf(id).is_none(),
                Role::PrevOfUnknown { .. } => unknown = true,
                Role::Record { .. } | Role::Case { .. } | Role::Pattern { .. } => {
                    return Err(INSTANCES);
                }
                Role::Call { .. } | Role::Apply(_) => {
                    // The model takes the name of an operation for the operation, also where a
                    // `let` or a `defop` binds it.
                    let head = self.tree.head(id);
                    if head.is_some_and(|head| Operation::of(head).is_some() || head == "list") {
                        self.out.unstated.get_or_insert(COLLECTION_FINDINGS);
                    }
                    let function = self.function_called(role).ok_or(INSTANCES)?;
                    let body = match &self.out.roles[function] {
                        Role::Fn { body, .. } => body,
                        Role::Defop(defop) if self.out.defops[*defop].circle.is_none() => {
                            &self.out.defops[*defop].body
                        }
                        Role::Defop(_) => return Ok(true),
                        _ => return Err(INSTANCES),
                    };
                    if seen.insert(function) {
                        todo.extend(ranges(body));
                    }
                }
                _ => {}
            }
        }
        if unknown {
            self.unstated(COLLECTION_FINDINGS);
        }
        Ok(false)
    }

    /// The function that a call calls: a `defop`, or what a `let` binds to the name, also through
    /// a name that a `let` binds to another; none where only a call knows it.
    fn function_called(&self, call: &Role) -> Option<usize> {
        let mut at = call;
        let mut seen = HashSet::new();
        loop {
            let used = match *at {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    return Some(self.out.defops[defop].node);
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
            let mut at = places.around[node];
            let function = loop {
                match at.map(|k| &self.out.roles[k]) {
                    None => return Ok(true),
                    Some(Role::Fn { .. } | Role::Defop(_)) => break at.expect("a node"),
                    Some(_) => at = places.around[at.expect("a node")],
                }
            };
            if !seen.insert(function) {
                continue;
            }
            let named = self.named_at(function, places);
            if named.is_empty() {
                return Ok(true);
            }
            let mut called = Vec::new();
            for place in named {
                match places.around[place].map(|k| (k, &self.tree.nodes()[k].item)) {
                    Some((
                        k,
                        Item::Seq {
                            bracket: Bracket::Round,
                            children,
                        },
                    )) => {
                        if children[0] == place {
                            called.push(place);
                        } else if !matches!(self.out.roles[k], Role::Operation { .. }) {
                            return Err(INSTANCES);
                        }
                    }
                    _ => return Err(INSTANCES),
                }
            }
            todo.extend(called.into_iter().rev());
        }
        Ok(false)
    }

    /// Where a function is named: a `defop` by its name, the `fn` that a `let` binds by the bound
    /// name, any other where it is written.
    fn named_at(&self, function: usize, places: &Places) -> Vec<usize> {
        if let Role::Defop(defop) = self.out.roles[function] {
            return places.defops[defop].clone();
        }
        let bound = self
            .out
            .bindings
            .iter()
            .position(|of| of.expression == function && self.out.roles[of.form].is_let());
        match bound {
            Some(binding) => {
                let uses = self.out.uses.iter().filter(|used| used.binding == binding);
                uses.map(|used| used.node).collect()
            }
            None => vec![function],
        }
    }
}
