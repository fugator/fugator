//! What is small, and what stands from tick to tick (`71-incremental`): INCR-17 to INCR-21, as far
//! as a finding rests on it: whether something stands for each element of a `for-each` (COLL-56).

use std::collections::HashSet;

use super::{COLLECTION_FINDINGS, ElementState, Role, Scoped, TOP_LEVEL_FORMS, Walk};
use crate::collection::Operation;
use crate::module;
use crate::part::LIBRARY;
use crate::read::{Bracket, Item, Tree};

/// The box of the model where only a call knows which function a value names (INCR-18).
const INSTANCES: &str = "small-instances";

/// What the reading knows of where functions are called.
struct Places {
    /// The node each node stands in.
    around: Vec<Option<usize>>,
    /// For each `defop` where its name stands.
    defops: Vec<Vec<usize>>,
}

impl Scoped {
    /// Whether it is a call of something of the program with the name of an operation over
    /// collections: the model takes it for the operation, also where a `let` or a `defop` binds the
    /// name.
    pub(super) fn is_named_as_an_operation(&self, tree: &Tree<'_>, call: usize) -> bool {
        let head = match self.roles[call] {
            Role::Call { .. } | Role::Apply(_) => tree.head(call),
            _ => None,
        };
        head.is_some_and(|head| Operation::of(head).is_some() || head == "list")
    }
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
        // The model goes over them in the order in which it is through with their collections, and
        // where one is open it says nothing on those behind it.
        let mut keyed = Vec::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            if let Role::ForEach {
                pairs,
                key: Some(_),
                body,
                ..
            } = role
                && self.out.state_of_elements[id] != ElementState::Some
            {
                let last = pairs.last().map_or(id, |&(_, over)| self.out.ends[over]);
                keyed.push((last, id, body.clone()));
            }
        }
        keyed.sort_unstable_by_key(|&(last, id, _)| (last, id));
        let mut standing = vec![false; nodes.len()];
        let mut is_open = false;
        for (_, id, body) in keyed {
            if is_open {
                standing[id] = true;
                continue;
            }
            let stands = self.not_small(&body).and_then(|more| match more {
                true => self.can_stand(id, &places),
                false => Ok(false),
            });
            match stands {
                Ok(stands) => standing[id] = stands,
                Err(open) => {
                    self.out.boxed.get_or_insert(open);
                    standing[id] = true;
                    is_open = true;
                }
            }
        }
        standing
    }

    /// Whether something computes there that is not small on the CPU: a list that is written out,
    /// what goes over a collection, and a recursive call (INCR-17, INCR-18). What stands in a `fn`
    /// computes where the `fn` is called (INCR-20).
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
                // Over events, too.
                Role::Count(_) => return Ok(true),
                // What nobody knows may be a call that is not small, and the cell of a `prev` of it
                // that of a name outside.
                Role::Unknown => unknown |= self.tree.leaf(id).is_none(),
                Role::PrevOfUnknown { .. } => unknown = true,
                // The head names a record or a case: no function that the text shows.
                role if role.is_built() => return Err(INSTANCES),
                // The model takes the bracket of a branch, or that of its pattern, for a call. Only the
                // library knows such a one, unless what stands at its head is a word of Fuga.
                Role::Branch { .. } => {
                    let head = self.tree.head(id).or_else(|| {
                        let pattern = *self.call_of(id)?.first()?;
                        self.tree.head(pattern)
                    });
                    if head.is_some_and(module::is_given) {
                        self.unstated(COLLECTION_FINDINGS);
                    }
                    return Err(LIBRARY);
                }
                Role::Broken => match self.tree.head(id) {
                    Some("for-each") => return Ok(true),
                    // A form of the top level, or what a name with a prefix computes that nothing
                    // in the program is.
                    Some(head) if TOP_LEVEL_FORMS.contains(&head) || module::is_prefixed(head) => {
                        return Err(LIBRARY);
                    }
                    // Whether what stands in a form that is written wrong computes, no rule says.
                    _ if self.has_brackets(id) => {
                        self.out.unstated.get_or_insert(COLLECTION_FINDINGS);
                    }
                    _ => {}
                },
                // A call where a form wants a name or a word: the same holds for what it computes.
                Role::Other if self.tree.head(id).is_some() => {
                    self.out.unstated.get_or_insert(COLLECTION_FINDINGS);
                }
                Role::Call { .. } | Role::Apply(_) => {
                    if self.out.is_named_as_an_operation(self.tree, id) {
                        self.out.unstated.get_or_insert(COLLECTION_FINDINGS);
                    }
                    let function = self.function_called(role).ok_or(INSTANCES)?;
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
                _ => {}
            }
        }
        if unknown {
            self.unstated(COLLECTION_FINDINGS);
        }
        Ok(false)
    }

    /// Whether a bracket stands behind the head of the form.
    fn has_brackets(&self, node: usize) -> bool {
        let mut behind = self.call_of(node).unwrap_or(&[]).iter().skip(1);
        behind.any(|&k| self.call_of(k).is_some())
    }

    /// The function that a call calls: a `defop`, or what a `let` binds to the name, also through
    /// a name that a `let` binds to another; none where only a call knows it, as at a method.
    fn function_called(&self, call: &Role) -> Option<usize> {
        let mut at = call;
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
