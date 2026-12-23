//! What a loop in a GPU body makes of texels that it reads: `(fold 0.0 (range 3) (fn [s i] (+ s (texel
//! r …))))` gives a value on the GPU (RASTER-33), but its type is that of its start value, for the model
//! as for the engine. Where only the type of a value on the GPU would show that the model stops at it
//! (box `raster-signatures`), such as at the condition of an `if`, the engine looks here whether one of
//! these values can come there.
//!
//! It looks at the text alone: such a value can lie in every expression that has one below it, in every
//! name for one, and in what a function that gets one gives. So it stops at more programs than the model.

use std::collections::HashMap;

use super::Checker;
use super::types::{ShapeKind, Type};
use crate::collection::Operation;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::{RASTER_TYPES, Role};

impl Checker<'_, '_> {
    pub(super) fn texels_of_loops(&mut self) {
        if self.texel_loops.is_empty() {
            return;
        }
        let reached = self.reached_by_texels();
        let any = |nodes: &[usize]| nodes.iter().any(|&k| reached[k]);
        let roles = self.scoped.roles.iter().enumerate();
        for (id, role) in roles.filter(|&(id, _)| reached[id]) {
            let stops = match role {
                Role::If { condition, .. } => any(&[*condition]),
                Role::Match { value, .. } => any(&[*value]),
                Role::Texel { place, .. } => any(&[*place]),
                Role::ForEach {
                    pairs, key, body, ..
                } => {
                    // What a pool holds lies on its side, not each element by itself.
                    let over = self.known[pairs[0].1].given.any_type();
                    let over = over.map(|of| self.types.now(of));
                    let over = over.and_then(|of| self.types.as_collection(of));
                    let pool = matches!(over, Some((ShapeKind::Pool, _)));
                    key.is_some_and(|key| any(&[key]))
                        || pool && body.last().is_some_and(|&last| reached[last])
                }
                Role::Pool { init, .. } => init.is_some_and(|init| any(&[init])),
                Role::Operation { of, args, options } => match of {
                    Operation::Fold | Operation::Sum | Operation::Count | Operation::Append => {
                        false
                    }
                    Operation::Iterate | Operation::IterateAll | Operation::Bounded => {
                        any(&args[1..2])
                    }
                    Operation::Filter => any(&args[1..]),
                    _ => any(args) || options.iter().any(|&(_, value)| any(&[value])),
                },
                Role::Apply(_) => any(&self.children(id)[1..]),
                Role::Make(_) | Role::Timed(_) | Role::Rel(_) => true,
                Role::Operator(Op::Library(_)) => {
                    self.unstated(LIBRARY);
                    return;
                }
                Role::Operator(Op::Equal) => {
                    // Over a record or an enum it looks at the parts.
                    let args = self.children(id).iter().filter(|&&arg| reached[arg]);
                    let types = args.filter_map(|&arg| self.known[arg].given.any_type());
                    let types: Vec<Type> = types.collect();
                    types
                        .into_iter()
                        .any(|of| matches!(self.types.now(of), Type::Defined(_)))
                }
                _ => false,
            };
            if stops {
                return self.unstated(RASTER_TYPES);
            }
        }
    }

    /// For each expression whether such a value can lie in it.
    fn reached_by_texels(&self) -> Vec<bool> {
        let scoped = self.scoped;
        let mut parents = vec![None; scoped.roles.len()];
        // The names by what they read, and the calls of each `defop`.
        let mut names: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut calls: HashMap<usize, Vec<usize>> = HashMap::new();
        for used in &scoped.uses {
            let read = scoped.bindings[used.binding].reads;
            names.entry(read).or_default().push(used.node);
        }
        // For a collection the binders and the parameters that stand for its elements.
        let mut binders: HashMap<usize, Vec<usize>> = HashMap::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            for &child in self.children(id) {
                parents[child] = Some(id);
            }
            match role {
                Role::Call { defop, .. } => {
                    calls
                        .entry(scoped.defops[*defop].node)
                        .or_default()
                        .push(id);
                }
                Role::Element(Some(list)) => binders.entry(*list).or_default().push(id),
                Role::Operation { of, args, .. } => {
                    let (list, function, param) = match (of, &args[..]) {
                        (Operation::Filter, [list, function]) => (list, function, 0),
                        (Operation::Fold, [_, list, function]) => (list, function, 1),
                        _ => continue,
                    };
                    let param = self.params_of(*function).get(param);
                    binders.entry(*list).or_default().extend(param);
                }
                _ => {}
            }
        }
        let mut reached = vec![false; scoped.roles.len()];
        let mut left: Vec<usize> = self.texel_loops.to_vec();
        while let Some(id) = left.pop() {
            if std::mem::replace(&mut reached[id], true) {
                continue;
            }
            for map in [&names, &calls, &binders] {
                left.extend(map.get(&id).into_iter().flatten());
            }
            if let Role::Operation { of, args, .. } = &scoped.roles[id]
                && *of != Operation::Filter
            {
                // What a loop begins with, and what a step gives, comes to the next step.
                left.extend(args.iter().filter_map(|&arg| self.params_of(arg).first()));
            }
            // The type of a raster shows what is on the GPU, and a call of a `defop` is lifted over
            // such a value: in its body each texel is a number.
            let parent = parents[id]
                .filter(|&parent: &usize| !matches!(scoped.roles[parent], Role::Generate { .. }));
            left.extend(parent);
        }
        reached
    }

    /// The parameters of the `fn` that this expression names or is.
    fn params_of(&self, mut id: usize) -> &[usize] {
        loop {
            match &self.scoped.roles[id] {
                Role::Fn { params, .. } => return params,
                Role::Name(used) => {
                    let binding = &self.scoped.bindings[self.scoped.uses[*used].binding];
                    if binding.reads >= id {
                        // A circle, or a parameter.
                        return &[];
                    }
                    id = binding.reads;
                }
                _ => return &[],
            }
        }
    }

    fn children(&self, id: usize) -> &[usize] {
        match &self.tree.nodes()[id].item {
            Item::Seq { children, .. } => children,
            Item::Leaf(_) => &[],
        }
    }
}
