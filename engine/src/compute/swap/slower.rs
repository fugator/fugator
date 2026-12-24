//! What the body of an `every-when` runs: its own code and what is called by its name in it (EVERY-20).

use std::collections::HashSet;

use super::forms::Version;
use super::has_a_cell;
use crate::scope::{Role, Scoped};

/// What is called by its name.
#[derive(Clone, Copy)]
enum Called {
    /// An operator or a `fn`, at this node.
    Code(usize),
    /// A method.
    Method,
}

pub(super) struct Slower {
    /// All that is called by its name, in order.
    called: Vec<(usize, Called)>,
    /// Of each node, how many before it act or have a cell.
    acting: Vec<usize>,
}

impl Slower {
    pub(super) fn of(scoped: &Scoped) -> Slower {
        let roles = || scoped.roles.iter().enumerate();
        let mut acting = vec![0];
        for (at, role) in roles() {
            let acts = matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
            acting.push(acting[at] + usize::from(acts || has_a_cell(role)));
        }
        let called = |role: &Role| match role {
            Role::Call { defop, .. } => {
                let of = &scoped.defops[*defop];
                Some(match of.method.is_some() || of.free {
                    true => Called::Method,
                    false => Called::Code(of.node),
                })
            }
            Role::Apply(used) => {
                let binding = scoped.uses[*used].binding;
                let expression = scoped.bindings[binding].expression;
                let is_a_fn = matches!(scoped.roles[expression], Role::Fn { .. });
                is_a_fn.then_some(Called::Code(expression))
            }
            _ => None,
        };
        Slower {
            called: roles()
                .filter_map(|(at, role)| Some((at, called(role)?)))
                .collect(),
            acting,
        }
    }
}

impl Version<'_> {
    /// The code that the body of this `every-when` is and calls by its name, also through that; and
    /// whether anything in it acts. With `methods` also that of the methods it can call.
    pub(super) fn runs(&self, every: usize, methods: bool) -> (Vec<u32>, bool) {
        let scoped = self.side.scoped;
        let Role::EveryWhen { body, .. } = &scoped.roles[every] else {
            unreachable!("an every-when")
        };
        let Slower { called, acting } = &self.run;
        let (mut todo, mut seen) = (body.clone(), HashSet::new());
        let (mut out, mut acts) = (Vec::new(), false);
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
                continue;
            }
            out.push(self.code.whole[node]);
            let end = scoped.ends[node];
            acts |= acting[node] < acting[end];
            let from = called.partition_point(|&(at, _)| at < node);
            let within = called[from..].iter().take_while(|&&(at, _)| at < end);
            for &(_, of) in within {
                match of {
                    Called::Code(of) => todo.push(of),
                    Called::Method if methods => {
                        let free = scoped.defops.iter().filter(|of| of.free);
                        todo.extend(free.map(|of| of.node));
                    }
                    Called::Method => {}
                }
            }
        }
        out.sort_unstable();
        (out, acts)
    }
}
