//! What the body of an `every-when` runs: its own code, what is called by its name in it (EVERY-20) and the functions that
//! it calls or hands on to what calls them (EVERY-25). Two bodies are the same code if each has the same text, and call by
//! call the same code is called; of a method that of the instance the call takes (IFACE-11), so that each instance of a
//! generic operator has its own answer.

use std::collections::HashSet;

use super::forms::Version;
use super::handed::{Frames, NONE};
use super::{Side, called, has_a_cell, reaching};
use crate::compute::instances::Types;
use crate::compute::mixing;
use crate::part::{FAULT, HINTS};
use crate::scope::{Declared, Role, Scoped};

/// What is called by its name.
#[derive(Clone, Copy)]
enum Called {
    /// This operator, or the method of an instance.
    Operator(usize),
    /// The methods with which the library mixes two values (IFACE-28).
    Mixed,
}

pub(super) struct Slower {
    /// All that is called by its name, in order.
    called: Vec<(usize, Called)>,
    /// Of each node, how many before it act or have a cell, also through an operator that they call or name; and the
    /// same where a `prev` over a hole has one, too.
    acting: [Vec<usize>; 2],
}

impl Slower {
    pub(super) fn of(side: Side<'_>) -> Slower {
        let scoped = side.scoped;
        let roles = || scoped.roles.iter().enumerate();
        let acting = [false, true].map(|of_holes| {
            let acts = |role: &Role| {
                let sends = matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
                sends || has_a_cell(role, of_holes)
            };
            let through = reaching(scoped, acts);
            let mut acting = vec![0];
            for (at, role) in roles() {
                let here = match role {
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => through[*defop],
                    role => acts(role),
                };
                acting.push(acting[at] + usize::from(here));
            }
            acting
        });
        let called = |at: usize, role: &Role| match role {
            Role::Call { defop, .. } => Some(Called::Operator(*defop)),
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

    /// What is called in this expression, which runs in these calls: where in its text, the code, and the calls in which
    /// that runs.
    fn calls(
        &self,
        frames: &mut Frames,
        (node, calls): (usize, usize),
    ) -> Result<Vec<(usize, usize, usize)>, &'static str> {
        let Side {
            scoped, checked, ..
        } = self.side;
        let end = scoped.ends[node];
        let mut out = Vec::new();
        if self.hands_on() {
            for (at, role) in (node..end).zip(&scoped.roles[node..end]) {
                let gives = matches!(
                    role,
                    Role::Bare { .. } | Role::Call { .. } | Role::Apply(_) | Role::Body { .. }
                );
                if (gives || self.origins.binding(at).is_some()) && self.is_called(at)? {
                    let functions = self.functions_at(frames, (at, calls))?.into_iter();
                    // The text of a function that stands there is that of the expression.
                    let named = functions.filter(|&(code, _)| code != at);
                    out.extend(named.map(|(code, within)| (at - node, code, within)));
                }
                for default in self.defaults_called(at)? {
                    let within = frames.within(self, calls, at);
                    let functions = self.functions_at(frames, (default, within))?.into_iter();
                    out.extend(functions.map(|(code, within)| (at - node, code, within)));
                }
            }
        }
        for (at, of) in self.run.within(node, end) {
            match of {
                Called::Operator(of) => {
                    let within = frames.within(self, calls, at);
                    let code = match scoped.defops[of].method {
                        Some(_) => scoped.method_at(of, frames.types(within).of.first()),
                        None => Some(of),
                    };
                    // Without an instance the checker has a finding.
                    out.extend(code.map(|code| (at - node, scoped.defops[code].node, within)));
                }
                Called::Mixed => {
                    let of = frames.types(calls).put_in(&checked.typed.mixed[&at]);
                    let within = frames.within(self, NONE, at);
                    let methods = mixing::methods(scoped, &of)?.into_iter();
                    out.extend(methods.map(|method| (at - node, method, within)));
                }
            }
        }
        out.sort_by_key(|&(at, ..)| at);
        Ok(out)
    }
}

/// Whether the bodies of these two `every-when` are the same code, each where it runs in these calls, the outermost first.
/// Where the program has functions that can go anywhere, the model reads that in its own way ([`super::handed`]). In the
/// operators that are `apart` a hint names something for some of their calls only: the texts of these do not tell, and that
/// is the reason to stop where nothing else differs.
pub(super) fn are_the_same_code(
    versions: &[Version<'_>; 2],
    everies: [usize; 2],
    around: &[Vec<usize>; 2],
    apart: &[Vec<usize>; 2],
) -> Result<bool, &'static str> {
    let by_rule = called::are_the_same(versions, everies, around, apart)?;
    if !versions.iter().any(Version::hands_on) {
        return by_rule.ok_or(FAULT);
    }
    let are_same = compare(versions, everies, around, apart)?;
    match by_rule == Some(are_same) {
        true => Ok(are_same),
        false => Err(FAULT),
    }
}

/// Whether one of these operators, or functions, of the two versions is `apart`.
pub(super) fn is_apart(
    versions: [&Version<'_>; 2],
    codes: [usize; 2],
    apart: &[Vec<usize>; 2],
) -> bool {
    let mut all = versions.iter().zip(codes).zip(apart);
    all.any(|((of, code), apart)| {
        matches!(&of.side.scoped.roles[code], Role::Defop(operator) if apart.contains(operator))
    })
}

/// Each pair is compared once for the types that an instance can tell apart, and so an operator that calls itself with
/// ever larger types comes to an end.
fn compare(
    versions: &[Version<'_>; 2],
    everies: [usize; 2],
    around: &[Vec<usize>; 2],
    apart: &[Vec<usize>; 2],
) -> Result<bool, &'static str> {
    let [old, new] = versions;
    let [a, b] = [(old, everies[0]), (new, everies[1])].map(|(of, every)| of.body_of(every));
    if a.len() != b.len() {
        return Ok(false);
    }
    let (mut before, calls_before) = Frames::of(old, &around[0]);
    let (mut after, calls_after) = Frames::of(new, &around[1]);
    let pairs = a.iter().zip(b);
    let mut todo: Vec<[(usize, usize); 2]> = pairs
        .map(|(&a, &b)| [(a, calls_before), (b, calls_after)])
        .collect();
    let mut seen = HashSet::new();
    let mut is_told = true;
    while let Some([a, b]) = todo.pop() {
        let told = [
            (a.0, told_apart(old.side.scoped, before.types(a.1))?),
            (b.0, told_apart(new.side.scoped, after.types(b.1))?),
        ];
        if !seen.insert(told) {
            continue;
        }
        if is_apart([old, new], [a.0, b.0], apart) {
            is_told = false;
        } else if old.code.whole[a.0] != new.code.whole[b.0] {
            return Ok(false);
        }
        let (called, others) = (old.calls(&mut before, a)?, new.calls(&mut after, b)?);
        if !(called.iter().map(|of| of.0)).eq(others.iter().map(|of| of.0)) {
            return Ok(false);
        }
        let both = called.into_iter().zip(others);
        todo.extend(both.map(|((_, a, calls), (_, b, others))| [(a, calls), (b, others)]));
    }
    is_told.then_some(true).ok_or(HINTS)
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
