//! What the body of an `every-when` runs, seen from outside: whether it acts or has state (EVERY-18), and by which methods
//! the types of a call differ. Whether two bodies are the same code says [`super::called`].

use super::forms::Version;
use super::{Side, has_a_cell, reaching};
use crate::compute::instances::Types;
use crate::compute::mixing;
use crate::scope::{Declared, Role, Scoped};

pub(super) struct Slower {
    /// Of each node, how many before it act or have a cell, also through an operator that they call or name; and the
    /// same where a `prev` over a hole has one, too.
    acting: [Vec<usize>; 2],
}

impl Slower {
    pub(super) fn of(side: Side<'_>) -> Slower {
        let scoped = side.scoped;
        let acting = [false, true].map(|of_holes| {
            let acts = |role: &Role| {
                let sends = matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
                sends || has_a_cell(role, of_holes)
            };
            let through = reaching(scoped, acts);
            let mut acting = vec![0];
            for (at, role) in scoped.roles.iter().enumerate() {
                let here = match role {
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => through[*defop],
                    role => acts(role),
                };
                acting.push(acting[at] + usize::from(here));
            }
            acting
        });
        Slower { acting }
    }
}

impl Version<'_> {
    /// Whether anything in the body of this `every-when` acts or has state, also in an operator that it calls or
    /// names (EVERY-18); with `of_holes` as if a `prev` over a hole had some. A `fn` that stands outside reads the
    /// context there, which is none of the body.
    pub(super) fn acts(&self, every: usize, of_holes: bool) -> bool {
        let acting = &self.run.acting[usize::from(of_holes)];
        let ends = &self.side.scoped.ends;
        let mut body = self.body_of(every).iter();
        body.any(|&node| acting[node] < acting[ends[node]])
    }

    pub(super) fn body_of(&self, every: usize) -> &[usize] {
        match &self.side.scoped.roles[every] {
            Role::EveryWhen { body, .. } => body,
            _ => unreachable!("an every-when"),
        }
    }

    /// What the type variables of the operator that is called there, under any name, or of which the name stands there,
    /// stand for.
    pub(super) fn types_at(&self, call: usize, around: &Types) -> Types {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let call = match scoped.roles[call] {
            Role::Apply(used) => scoped.function_behind(tree, used).unwrap_or(call),
            _ => call,
        };
        let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = scoped.roles[call] else {
            return Types::default();
        };
        let fixed = self.side.checked.typed.fixed.get(&call);
        let variables = &scoped.defops[defop].variables;
        around.at_a_use(variables, fixed.map_or(&[], |fixed| fixed))
    }
}

/// Of each of these types the methods of the program that compute there: only by them does the code differ.
pub(super) fn told_apart(scoped: &Scoped, types: &Types) -> Result<Vec<Vec<usize>>, &'static str> {
    let of_one = |of: &Declared| {
        let own = scoped.interfaces.iter().filter_map(|i| {
            let methods = i
                .instances
                .get(of)
                .or_else(|| i.instances.get(of.off_the_gpu()));
            methods.map(|methods| methods.iter().copied().flatten())
        });
        let mut methods: Vec<usize> = own.flatten().collect();
        methods.sort_unstable();
        methods.extend(mixing::methods(scoped, of)?);
        Ok(methods)
    };
    types.of.iter().map(of_one).collect()
}
