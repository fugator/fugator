//! Where a version of the program has functions beside the heads of its calls (EVERY-25); which one arrives where stands
//! in [`super::called`].

use std::collections::{HashMap, HashSet};

use super::Side;
use super::forms::Version;
use crate::hints::value_place;
use crate::scope::Role;

/// How many expressions the engine looks at to follow the functions of a program, how many of them for one, and through
/// how many operators, each of which hands on what it gets.
pub(super) const MOST_VISITED: usize = 1 << 22;
pub(super) const MOST_FOR_ONE: usize = 1 << 12;
pub(super) const DEEPEST: usize = 200;

/// The reason to stop at more.
pub(super) const FOLLOWED: &str = "a function that is handed on further than the engine follows";

/// Where the functions of a version go.
pub(super) struct Handed {
    /// Whether a function can have a name or go anywhere at all.
    any: bool,
    /// The binding of each parameter, and of each expression to which a `let` gives a name.
    bound: HashMap<usize, usize>,
    /// Whether one goes to a method that reads it in one instance and not in another.
    differs: bool,
}

impl Handed {
    pub(super) fn of(side: Side<'_>) -> Handed {
        let scoped = side.scoped;
        let bindings = scoped.bindings.iter().enumerate();
        let bound = bindings.map(|(k, of)| (of.expression, k)).collect();
        let mut roles = scoped.roles.iter();
        let any = roles.any(|role| matches!(role, Role::Fn { .. } | Role::Bare { .. }));
        Handed {
            any,
            differs: any && methods_differ(side, &bound),
            bound,
        }
    }
}

/// Whether a call hands a function to a method that reads it in one instance and not in another.
fn methods_differ(side: Side<'_>, bound: &HashMap<usize, usize>) -> bool {
    let Side {
        tree,
        scoped,
        checked,
        ..
    } = side;
    let read: HashSet<usize> = scoped.uses.iter().map(|of| of.binding).collect();
    let mut calls = 0..scoped.roles.len();
    calls.any(|call| {
        let args = match checked.meant.by(call).len() > 1 {
            true => &tree.children(call)[1..],
            false => &[],
        };
        args.iter().any(|&arg| {
            let given = checked.meant.given_to(tree, scoped, call, arg);
            let params = given.into_iter().filter_map(|(function, k)| {
                let leaf = scoped.params_of(function).get(k)?;
                bound.get(leaf).copied()
            });
            let of_functions = params.filter(|&k| {
                let of = checked.held.get(&scoped.bindings[k].name);
                of.is_none_or(|of| of.function || of.is_open || of.is_cut)
            });
            let are_read: HashSet<bool> = of_functions.map(|k| read.contains(&k)).collect();
            are_read.len() > 1
        })
    })
}

impl Version<'_> {
    /// Whether a function can arrive anywhere by a name.
    pub(super) fn hands_on(&self) -> bool {
        self.handed.any
    }

    /// Whether the model may count a function as called that a method calls only in another instance (#837).
    pub(super) fn hands_to_other_methods(&self) -> bool {
        self.handed.differs
    }

    /// The binding of the parameter at this leaf.
    pub(super) fn binding_of(&self, param: usize) -> Option<usize> {
        self.handed.bound.get(&param).copied()
    }

    /// Whether the value of this place does not go on from there without a call: under a name, out of a `let` or a `do`,
    /// at the end of an operator, a `fn` or a method, or as the default of a parameter.
    pub(super) fn stays(&self, node: usize) -> bool {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let is_an_end = tree.parent(node).is_some_and(|up| {
            let is_a_function = matches!(scoped.roles[up], Role::Fn { .. } | Role::Defop(_));
            is_a_function && tree.children(up).last() == Some(&node)
        });
        let name = self.handed.bound.get(&node);
        name.is_none_or(|&binding| self.origins.bound(binding).is_none())
            && value_place(tree, scoped, node) == node
            && !is_an_end
            && !scoped.is_default(node)
    }
}
