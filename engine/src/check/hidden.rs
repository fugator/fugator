//! What the model does not see of the types of a program while it checks it: a reader of a port or a
//! Control has no type there that it knows, and what meets one before anything fixed its type counts
//! as known from then on and fits every type (box `raster-signatures` in `67-rasters`). Which
//! instance a method takes hangs on such a type, and the model stops where it does not know it. The
//! first check, without the types of the ports, notes the uses where that may be so; the engine
//! gives no value there ([`TYPE_AT_A_PORT`](crate::port::TYPE_AT_A_PORT)).
//!
//! In the body of an operator the model does not know the type of a `Stored` either, although
//! STORE-14 says it: a check that leaves it out like that of a port shows where that matters.
//!
//! This looks at more than the model does, never at less: a use may be noted that the model sees.

use std::collections::HashSet;

use super::types::Type;
use super::{Checker, Given};
use crate::effect::Goal;
use crate::op::Op;
use crate::read::Item;
use crate::scope::{Declared, Role, Scoped, Target};

/// What the model does not see of the types while those of the ports are not known. Empty in a check
/// with those types, and where nothing reads a port.
#[derive(Default)]
pub(super) struct Hidden {
    /// The nodes that read a port, or send to an output of `main`, in the order of their numbers.
    readers: Vec<usize>,
    /// The nodes in the body of an operator that read a `Stored` or save one, where the check leaves
    /// out its type.
    unread: HashSet<usize>,
    /// For each node whether a reader gives it, or something that may have met one.
    blurred: Vec<bool>,
    /// For each node whether nothing in it fixes its type: it hangs on its names, whose uses meet
    /// at last (TYPE-02).
    loose: Vec<bool>,
    /// For each node whether what stands around it may let its type meet that of a reader.
    meets: Vec<bool>,
    /// The uses with a type variable that needs an interface and that no argument fixes.
    waiting: HashSet<usize>,
    /// The uses of which the model may not see what such a variable stands for.
    pub(super) unseen: HashSet<usize>,
    /// Whether a call gives a type that the model may not see.
    pub(super) hides: bool,
}

impl Hidden {
    /// What a check without the types of the ports does not see, or one that leaves out the types of
    /// these nodes, which read a `Stored` or save one.
    pub(super) fn new(scoped: &Scoped, unread: HashSet<usize>) -> Hidden {
        let reads = |role: &Role| {
            let to_main = |goal: &Goal| matches!(goal, Goal::Main(_));
            matches!(role, Role::Read(_))
                || matches!(role, Role::Send { goal, .. } if to_main(goal))
        };
        let roles = scoped.roles.iter().enumerate();
        let readers: Vec<usize> = roles
            .filter(|(id, role)| reads(role) || unread.contains(id))
            .map(|(id, _)| id)
            .collect();
        let nodes = match readers.is_empty() {
            true => 0,
            false => scoped.roles.len(),
        };
        Hidden {
            readers,
            unread,
            blurred: vec![false; nodes],
            loose: vec![true; nodes],
            ..Hidden::default()
        }
    }
}

impl Checker<'_, '_> {
    /// Whether the check leaves out the type of the `Stored` that the node reads or saves.
    pub(super) fn is_unread(&self, id: usize) -> bool {
        self.hidden.unread.contains(&id)
    }

    /// Whether the checker does not know the types of ports, and the program reads one.
    pub(super) fn leaves_out_ports(&self) -> bool {
        !self.hidden.readers.is_empty()
    }

    /// Whether the checker does not know the types of ports, and a reader of one stands in the same
    /// form on the top level as this node: no type reaches further than such a form.
    pub(super) fn is_beside_a_reader(&self, id: usize) -> bool {
        let readers = &self.hidden.readers;
        if readers.is_empty() {
            return false;
        }
        let tops = self.tree.tops();
        let top = tops[tops.partition_point(|&top| top <= id) - 1];
        let next = readers.get(readers.partition_point(|&reader| reader < top));
        next.is_some_and(|&reader| reader < self.scoped.ends[top])
    }

    /// Whether only literals without a point say the type `t` of a use at `id` in a form with a
    /// reader: whether they are of the type `Float` may hang on it (NUM-08).
    pub(super) fn is_a_literal_beside_a_reader(&mut self, id: usize, t: Type) -> bool {
        matches!(t, Type::Number(group) if self.numbers.kind(group).is_none())
            && self.is_beside_a_reader(id)
    }

    /// Notes of a node, once its type is known, whether a reader may have a part in it, and
    /// whether something in it fixes it.
    pub(super) fn note_hidden(&mut self, id: usize) {
        if self.hidden.readers.is_empty() {
            return;
        }
        let scoped = self.scoped;
        let settled = self.is_settled(self.known[id].given);
        let blurred = |k: usize| self.hidden.blurred[k];
        let loose = |k: usize| self.hidden.loose[k];
        let of_name = |used: usize| blurred(scoped.bindings[scoped.uses[used].binding].reads);
        let parts = match &self.tree.nodes()[id].item {
            Item::Seq { children, .. } => &children[..],
            Item::Leaf(_) => &[],
        };
        let any = parts.iter().any(|&k| blurred(k));
        let (blur, loosen) = match &scoped.roles[id] {
            // An element has the type of what it comes from.
            Role::Read(_) | Role::Arg | Role::Element(_) => (true, true),
            Role::Literal => (false, false),
            Role::Name(used) => (of_name(*used), true),
            Role::Apply(used) => (of_name(*used) || any, true),
            Role::Body { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. } => match body.last() {
                Some(&last) => (blurred(last), loose(last)),
                None => (any, true),
            },
            Role::Fn { body, .. } => (body.last().is_some_and(|&last| blurred(last)), true),
            Role::If {
                then, otherwise, ..
            } => (
                blurred(*then) || blurred(*otherwise),
                loose(*then) && loose(*otherwise),
            ),
            Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                let mut given = branches.iter().map(|&k| self.expression_of(k));
                let all = given.clone().all(loose);
                (given.any(blurred), all)
            }
            Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } => {
                let back = match target {
                    // A name whose expression is not checked yet may still meet a reader, if the
                    // start value does not fix its type.
                    Target::Name(used) => {
                        let expression = scoped.bindings[scoped.uses[*used].binding].expression;
                        let checked = self.known[expression].given != Given::NoValue;
                        of_name(*used) || !checked && loose(*start)
                    }
                    Target::Expression(back) => blurred(*back),
                    Target::Given(_) => true,
                };
                (back || blurred(*start), loose(*start))
            }
            // What it reads says nothing of its type.
            Role::Prev {
                start: Some(start), ..
            } => (blurred(*start), loose(*start)),
            Role::With { record, .. } => (blurred(*record), loose(*record)),
            Role::Content { .. } if self.is_unread(id) => (true, true),
            // Their types are written.
            Role::Record { .. } | Role::Case { .. } | Role::Param(_) | Role::Content { .. } => {
                (false, false)
            }
            Role::Moment(_) | Role::Timed(_) | Role::Make(_) | Role::Fired(_) => (any, false),
            Role::Operator(Op::Less | Op::Equal | Op::Not) => (any, false),
            Role::Operator(Op::Add | Op::Subtract | Op::Multiply | Op::Divide) => {
                (any, parts[1..].iter().all(|&k| loose(k)))
            }
            Role::Call { defop, args, .. } => {
                let of = &scoped.defops[*defop];
                let of_result = |declared: &Declared| {
                    let mut variables = of.variables.clone();
                    variables.any(|v| of.result.holds(v) && declared.holds(v))
                };
                let variable = of.variables.clone().any(|v| of.result.holds(v));
                let mut given = args.iter().zip(&of.types).filter(|(_, of)| of_result(of));
                (given.any(|(&k, _)| blurred(k)), variable)
            }
            _ => (any, true),
        };
        // What gets no type for another reason, the model may not see either; a call gets none where
        // a reader is an argument whose type is written, and then the others say what it gives.
        let of = self.known[id];
        let untyped = !matches!(of.given, Given::Typed(_));
        let is_call = matches!(scoped.roles[id], Role::Call { .. });
        self.hidden.blurred[id] = blur || untyped && (of.flawed || !is_call);
        self.hidden.loose[id] = loosen || !settled;
    }

    /// Whether a reader has a part in the type of the node, while those of the ports are not known.
    pub(super) fn is_from_a_reader(&self, id: usize) -> bool {
        self.hidden.blurred.get(id).is_some_and(|&of| of)
    }

    /// Whether the node has no type of its own, as a reader stands in its form and has a part in it.
    pub(super) fn is_untyped_by_a_reader(&self, id: usize) -> bool {
        let typed = matches!(self.known[id].given, Given::Typed(_));
        !typed && self.is_beside_a_reader(id) && self.is_from_a_reader(id)
    }

    /// Whether nothing in the type is left to be fixed.
    fn is_settled(&mut self, given: Given) -> bool {
        let Given::Typed(of) = given else {
            return false;
        };
        let mut todo = vec![of];
        let mut met = HashSet::new();
        while let Some(of) = todo.pop() {
            match self.types.now(of) {
                Type::Var(_) => return false,
                Type::Number(group) if self.numbers.kind(group).is_none() => return false,
                Type::Made(shape) if met.insert(shape) => {
                    todo.extend(self.types.parts(shape));
                }
                _ => {}
            }
        }
        true
    }

    /// For each type variable of what a call at `id` takes, whether it is one that a reader may
    /// meet: at first each, in a form with a reader.
    pub(super) fn open_beside_a_reader(&self, id: usize, defop: usize) -> Vec<bool> {
        vec![self.is_beside_a_reader(id); self.scoped.defops[defop].variables.len()]
    }

    /// The argument `k` of a call at `id` meets the type variables of its parameter that are still
    /// `open`: a type of its own fixes them. Whether the model may not see from here on what the
    /// call gives.
    pub(super) fn meets(
        &mut self,
        id: usize,
        open: &mut [bool],
        (defop, declared): (usize, &Declared),
        k: usize,
    ) -> bool {
        if !open.contains(&true) {
            return false;
        }
        let scoped = self.scoped;
        let of = &scoped.defops[defop];
        let blurred = self.hidden.blurred[k];
        let mut hidden = false;
        for (variable, open) in of.variables.clone().zip(open) {
            if !*open || !declared.holds(variable) {
                continue;
            }
            if blurred {
                hidden |= of.result.holds(variable);
                if !scoped.variables[variable].needs.is_empty() {
                    self.hidden.unseen.insert(id);
                }
            }
            *open = !blurred && self.hidden.loose[k];
        }
        hidden
    }

    /// Notes a call at `id` with a type variable that needs an interface and is still `open` after
    /// the arguments: what it stands for may hang on what stands around the call.
    pub(super) fn wait_for_the_rest(&mut self, id: usize, defop: usize, open: &[bool]) {
        let scoped = self.scoped;
        let of = &scoped.defops[defop];
        let mut open = of.variables.clone().zip(open);
        if open
            .any(|(v, &open)| open && of.result.holds(v) && !scoped.variables[v].needs.is_empty())
        {
            self.hidden.waiting.insert(id);
        }
    }

    /// Whether the model may not see what a type variable that needs an interface stands for at the
    /// use at `id`.
    pub(super) fn is_unseen(&self, id: usize) -> bool {
        let of = &self.hidden;
        of.unseen.contains(&id) || of.waiting.contains(&id) && of.meets[id]
    }

    /// Notes for every node whether what stands around it may let its type meet that of a reader,
    /// from the outside in.
    pub(super) fn meet_readers(&mut self) {
        if self.hidden.waiting.is_empty() {
            return;
        }
        let scoped = self.scoped;
        let blurred = &self.hidden.blurred;
        // Whether another of these than `k` is blurred.
        let beside = |all: usize, k: usize| all > usize::from(blurred[k]);
        let mut meets = vec![true; scoped.roles.len()];
        for id in scoped.main(self.tree) {
            meets[id] = false;
        }
        for (id, role) in scoped.roles.iter().enumerate() {
            let out = meets[id];
            match role {
                Role::Body { bound, body } => {
                    // The uses of a name have types of their own, which meet at last (TYPE-02).
                    bound.iter().chain(body).for_each(|&k| meets[k] = false);
                    body.last().into_iter().for_each(|&k| meets[k] = out);
                }
                Role::ResetWhen { condition, body }
                | Role::EveryWhen {
                    condition, body, ..
                } => {
                    body.iter().for_each(|&k| meets[k] = false);
                    body.last().into_iter().for_each(|&k| meets[k] = out);
                    meets[*condition] = false;
                }
                Role::If {
                    condition,
                    then,
                    otherwise,
                } => {
                    meets[*condition] = false;
                    meets[*then] = out || blurred[*otherwise];
                    meets[*otherwise] = out || blurred[*then];
                }
                Role::Match { value, branches } => {
                    let given = || branches.iter().map(|&k| self.expression_of(k));
                    let all = given().filter(|&k| blurred[k]).count();
                    given().for_each(|k| meets[k] = out || beside(all, k));
                    meets[*value] = false;
                }
                Role::Fade {
                    value,
                    time,
                    branches,
                    ..
                } => {
                    let given = || branches.iter().map(|&k| self.expression_of(k));
                    let all = given().filter(|&k| blurred[k]).count();
                    given().for_each(|k| meets[k] = out || beside(all, k));
                    meets[*value] = false;
                    time.iter().for_each(|&k| meets[k] = false);
                }
                Role::Prev {
                    target: Target::Expression(back),
                    start: Some(start),
                    delay: None,
                } => {
                    meets[*back] = out || blurred[*start];
                    meets[*start] = out || blurred[*back];
                }
                Role::Prev {
                    target,
                    start,
                    delay: Some(_),
                } => {
                    if let Target::Expression(read) = target {
                        meets[*read] = false;
                    }
                    if let Some(start) = start {
                        meets[*start] = out;
                    }
                }
                // What an operator gives where a reader stands beside, fixes nothing.
                Role::Operator(Op::Less | Op::Equal | Op::Not) => {
                    self.args(id).iter().for_each(|&k| meets[k] = false);
                }
                Role::Operator(Op::Add | Op::Subtract | Op::Multiply | Op::Divide) => {
                    self.args(id).iter().for_each(|&k| meets[k] = out);
                }
                Role::Record { values, .. } => {
                    values.iter().for_each(|&(_, k)| meets[k] = false);
                }
                Role::Case { parts, .. } => parts.iter().for_each(|&k| meets[k] = false),
                Role::With { record, values, .. } => {
                    values.iter().for_each(|&(_, k)| meets[k] = false);
                    meets[*record] = out;
                }
                Role::Send {
                    value,
                    goal: Goal::Own(_),
                } => meets[*value] = false,
                Role::Save { value, .. } if !self.is_unread(id) => meets[*value] = false,
                Role::Defop(defop) => {
                    let body = &scoped.defops[*defop].body;
                    body.iter().for_each(|&k| meets[k] = false);
                }
                Role::Call { defop, args, .. } => {
                    let of = &scoped.defops[*defop];
                    let given = || args.iter().zip(&of.types).filter(|&(&k, _)| k > id);
                    given().for_each(|(&k, _)| meets[k] = false);
                    for v in of.variables.clone() {
                        let all = given().filter(|(k, of)| of.holds(v) && blurred[**k]);
                        let all = all.count();
                        for (&k, _) in given().filter(|(_, of)| of.holds(v)) {
                            meets[k] |= out && of.result.holds(v) || beside(all, k);
                        }
                    }
                }
                _ => {}
            }
        }
        self.hidden.meets = meets;
    }

    /// The arguments of a call.
    fn args(&self, id: usize) -> &[usize] {
        match &self.tree.nodes()[id].item {
            Item::Seq { children, .. } => &children[1..],
            Item::Leaf(_) => &[],
        }
    }
}
