//! What the body of an `every-when` runs: its own code and what is called by its name in it (EVERY-20). Two bodies
//! are the same code if each has the same text, and call by call the same code is called; of a method that of the
//! instance the call takes (IFACE-11), so that each instance of a generic operator has its own answer.

use std::collections::HashSet;

use super::forms::Version;
use super::{Side, has_a_cell};
use crate::compute::instances::Types;
use crate::compute::mixing;
use crate::scope::{Declared, Role, Scoped};

/// What is called by its name.
#[derive(Clone, Copy)]
enum Called {
    /// This operator, or the method of an instance.
    Operator(usize),
    /// The `fn` at this node.
    Fn(usize),
    /// The methods with which the library mixes two values (IFACE-28).
    Mixed,
}

pub(super) struct Slower {
    /// All that is called by its name, in order.
    called: Vec<(usize, Called)>,
    /// Of each node, how many before it act or have a cell; and the same where a `prev` over a hole has one, too.
    acting: [Vec<usize>; 2],
}

impl Slower {
    pub(super) fn of(side: Side<'_>) -> Slower {
        let scoped = side.scoped;
        let roles = || scoped.roles.iter().enumerate();
        let acting = [false, true].map(|of_holes| {
            let mut acting = vec![0];
            for (at, role) in roles() {
                let acts = matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
                acting.push(acting[at] + usize::from(acts || has_a_cell(role, of_holes)));
            }
            acting
        });
        let called = |at: usize, role: &Role| match role {
            Role::Call { defop, .. } => Some(Called::Operator(*defop)),
            Role::Apply(used) => {
                let binding = scoped.uses[*used].binding;
                let expression = scoped.bindings[binding].expression;
                let is_a_fn = matches!(scoped.roles[expression], Role::Fn { .. });
                is_a_fn.then_some(Called::Fn(expression))
            }
            _ => {
                let mixed = &side.checked.typed.mixed;
                mixed.contains_key(&at).then_some(Called::Mixed)
            }
        };
        Slower {
            called: roles()
                .filter_map(|(at, role)| Some((at, called(at, role)?)))
                .collect(),
            acting,
        }
    }

    /// What is called by its name in this expression, in order.
    fn within(&self, node: usize, end: usize) -> impl Iterator<Item = (usize, Called)> {
        let from = self.called.partition_point(|&(at, _)| at < node);
        let within = self.called[from..].iter().copied();
        within.take_while(move |&(at, _)| at < end)
    }
}

/// An expression of the run, with what the type variables of the operator around it stand for.
type In<'t> = (usize, &'t Types);

impl Version<'_> {
    /// Whether anything in the body of this `every-when` acts or has state, also through what it calls by its name;
    /// with `of_holes` as if a `prev` over a hole had some.
    pub(super) fn acts(&self, every: usize, of_holes: bool) -> bool {
        let scoped = self.side.scoped;
        let acting = &self.run.acting[usize::from(of_holes)];
        let (mut todo, mut seen) = (self.body_of(every).to_vec(), HashSet::new());
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
                continue;
            }
            let end = scoped.ends[node];
            if acting[node] < acting[end] {
                return true;
            }
            // A method neither acts nor has state (PURE-22).
            todo.extend(self.run.within(node, end).filter_map(|(_, of)| match of {
                Called::Operator(of) if scoped.defops[of].method.is_none() => {
                    Some(scoped.defops[of].node)
                }
                Called::Fn(of) => Some(of),
                Called::Operator(_) | Called::Mixed => None,
            }));
        }
        false
    }

    fn body_of(&self, every: usize) -> &[usize] {
        match &self.side.scoped.roles[every] {
            Role::EveryWhen { body, .. } => body,
            _ => unreachable!("an every-when"),
        }
    }

    /// What the type variables of the operator that is called there stand for.
    fn types_at(&self, call: usize, around: &Types) -> Types {
        let Role::Call { defop, .. } = self.side.scoped.roles[call] else {
            return Types::default();
        };
        let fixed = self.side.checked.typed.fixed.get(&call);
        let variables = &self.side.scoped.defops[defop].variables;
        around.at_a_use(variables, fixed.map_or(&[], |fixed| fixed))
    }

    /// The same of the innermost of these calls, from the outermost on.
    pub(super) fn types_within(&self, calls: impl Iterator<Item = usize>) -> Types {
        calls.fold(Types::default(), |around, call| {
            self.types_at(call, &around)
        })
    }

    /// What is called in this expression: where in its text, the code, and what the type variables stand for there.
    /// None where nothing is to be said, for a type is too large.
    fn calls(&self, (node, types): In<'_>) -> Result<Vec<(usize, usize, Types)>, &'static str> {
        let Side {
            scoped, checked, ..
        } = self.side;
        let mut out = Vec::new();
        for (at, of) in self.run.within(node, scoped.ends[node]) {
            let mut call = |code, types| out.push((at - node, code, types));
            match of {
                Called::Operator(of) => {
                    let there = self.types_at(at, types);
                    let code = match scoped.defops[of].method {
                        Some(_) => scoped.method_at(of, there.of.first()),
                        None => Some(of),
                    };
                    // Without an instance the checker has a finding.
                    if let Some(code) = code {
                        call(scoped.defops[code].node, there);
                    }
                }
                Called::Fn(of) => call(of, types.clone()),
                Called::Mixed => {
                    let of = types.put_in(&checked.typed.mixed[&at]);
                    for method in mixing::methods(scoped, &of)? {
                        call(method, Types::default());
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Whether the bodies of these two `every-when` are the same code, each where these types stand for the variables
/// around it. Each pair is compared once for the types that an instance can tell apart, and so an operator that calls
/// itself with ever larger types comes to an end.
pub(super) fn are_the_same_code(
    versions: &[Version<'_>; 2],
    everies: [usize; 2],
    around: [Types; 2],
) -> Result<bool, &'static str> {
    let [old, new] = versions;
    let [a, b] = [(old, everies[0]), (new, everies[1])].map(|(of, every)| of.body_of(every));
    if a.len() != b.len() {
        return Ok(false);
    }
    let pairs = a.iter().zip(b);
    let mut todo: Vec<[(usize, Types); 2]> = pairs
        .map(|(&a, &b)| [(a, around[0].clone()), (b, around[1].clone())])
        .collect();
    let mut seen = HashSet::new();
    while let Some([(a, types_of_a), (b, types_of_b)]) = todo.pop() {
        let told = [
            (a, told_apart(old.side.scoped, &types_of_a)?),
            (b, told_apart(new.side.scoped, &types_of_b)?),
        ];
        if !seen.insert(told) {
            continue;
        }
        if old.code.whole[a] != new.code.whole[b] {
            return Ok(false);
        }
        let (called, others) = (old.calls((a, &types_of_a))?, new.calls((b, &types_of_b))?);
        if !(called.iter().map(|of| of.0)).eq(others.iter().map(|of| of.0)) {
            return Ok(false);
        }
        let both = called.into_iter().zip(others);
        todo.extend(both.map(|((_, a, types), (_, b, others))| [(a, types), (b, others)]));
    }
    Ok(true)
}

/// Of each of these types the methods of the program that compute there: only by them does the code differ.
fn told_apart(scoped: &Scoped, types: &Types) -> Result<Vec<Vec<usize>>, &'static str> {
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
