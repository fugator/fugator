//! Calls of own signs (`84-own-signs`): `+`, `-`, `*` and `/` where a value has a type of the program
//! (SIGN-05), and a number beside one (SIGN-06). Which `defop` such a call means shows only here; the tree
//! then names it ([`crate::sign::Calls`]), and the program is checked anew with it.

use std::collections::{HashMap, HashSet};

use super::operators::{Call, What};
use super::types::{ANY, FLOAT, INT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::op::Op;
use crate::read::Tree;
use crate::scope::{Defop, Scoped};
use crate::sign::Calls;

/// The calls of own signs that no node of the tree names yet.
///
/// One with a finding of its own stays as it is, so that it has that finding in the tree with the names too.
pub(crate) fn own_calls(tree: &Tree<'_>, scoped: &Scoped) -> Calls {
    Checker::typed(tree, scoped, None).meant()
}

/// The operator of such a call.
fn op_of(call: &Call) -> Option<Op> {
    match call.what {
        What::Pair(op, _) => Some(op),
        What::Negation => Some(Op::Subtract),
        _ => None,
    }
}

impl<'t> Checker<'t, '_> {
    /// The calls of own signs. One with a finding of its own means none (SIGN-05): it stays as it is, so that it has the
    /// same finding in the tree that names the others.
    pub(super) fn meant(&self) -> Calls {
        let found_in: HashSet<usize> = self.found_in.values().flatten().copied().collect();
        let calls = self.own_calls.iter().map(|(&call, &top)| (call, top));
        calls
            .filter(|&((node, _), _)| !found_in.contains(&node))
            .collect()
    }

    /// The own signs for this operator with as many parameters as the call has arguments, each with its place
    /// among [`Scoped::defops`].
    fn signs(&self, call: &Call) -> impl Iterator<Item = (usize, &'t Defop)> + use<'t> {
        let (op, count) = (op_of(call), call.args.len());
        let signs = self.scoped.defops.iter().enumerate();
        signs.filter(move |(_, of)| {
            of.sign.is_some() && of.sign == op && of.is_typed && of.params.len() == count
        })
    }

    /// Whether an own sign has this type at argument `k`.
    pub(super) fn is_in_a_sign(&mut self, call: &Call, k: usize) -> bool {
        let of = call.args[k].0;
        self.signs(call).any(|(_, sign)| {
            let want = self.declared(&sign.types[k]);
            self.types.fits(want, of)
        })
    }

    /// Whether an own sign gives this type.
    pub(super) fn is_given_by_a_sign(&mut self, call: &Call, given: Type) -> bool {
        self.signs(call).any(|(_, sign)| {
            let result = self.result_of(sign, call.node);
            self.types.fits(result, given)
        })
    }

    /// Whether an own sign for such a call gives a function or something that holds one.
    pub(super) fn a_sign_gives_a_function(&mut self, call: &Call) -> bool {
        self.signs(call).any(|(_, sign)| {
            let result = self.declared(&sign.result);
            self.types.has_function(result)
        })
    }

    /// What a call of the sign gives: a type variable in it is a fresh one there.
    fn result_of(&mut self, sign: &Defop, node: usize) -> Type {
        let line = self.line(node);
        let fresh = sign.variables.clone().map(|k| (k, self.types.var(line)));
        let fresh: HashMap<usize, Type> = fresh.collect();
        let result = self.declared(&sign.result);
        self.types.substituted(result, &fresh)
    }

    /// The signs that fit what is known of the arguments.
    fn fitting_signs(&mut self, call: &Call) -> Vec<(usize, &'t Defop)> {
        let signs = self.signs(call);
        let fits = |&(_, sign): &(usize, &Defop)| {
            call.args.iter().zip(&sign.types).all(|(&(of, _), want)| {
                let want = self.declared(want);
                self.types.fits(want, of)
            })
        };
        signs.filter(fits).collect()
    }

    /// The type of a call where a value has a type of the program: what the own sign for the types of the
    /// arguments gives, once they are known whole, or a finding where none fits what is known of them. None
    /// where no argument has such a type.
    pub(super) fn own_call(&mut self, call: &Call) -> Option<Type> {
        let op = op_of(call)?;
        // The poses of the library are none, and those that devices deliver are.
        let is_own = |&(of, _): &(Type, usize)| matches!(self.types.name(of), Some(Name::Defined(of)) if !self.scoped.is_spatial(of));
        if !call.args.iter().any(is_own) {
            return None;
        }
        if self.scoped.unread_signs.contains(&op) {
            self.note_unread_sign(call.node);
            return Some(ANY);
        }
        if self.fitting_signs(call).is_empty() {
            return Some(self.no_sign(call));
        }
        self.expect_a_float(call);
        let out = self.of_what_waits(call);
        self.computed.push((call.clone(), out, true));
        self.soon(Later::Own {
            call: call.clone(),
            out,
        });
        Some(out)
    }

    /// The types that a call of an own sign waits for: none where no sign fits any more.
    pub(super) fn own_waits_for(&mut self, call: &Call) -> Vec<u32> {
        let mut open = Vec::new();
        for &(of, _) in &call.args {
            open.extend(self.types.open(of));
        }
        match self.fitting_signs(call).is_empty() {
            true => Vec::new(),
            false => open,
        }
    }

    /// The types of the arguments are known, or no sign fits them.
    pub(super) fn own_sign(&mut self, call: &Call, out: Type) {
        let of = match self.fitting_signs(call)[..] {
            [] => self.no_sign(call),
            [(defop, sign)] if !call.args.iter().any(|&(of, _)| self.types.has_open(of)) => {
                let tops = self.tree.tops();
                let top = tops.binary_search(&sign.node).expect("it is read");
                let step = match call.what {
                    What::Pair(_, step) => step,
                    _ => 0,
                };
                self.note_own_call((call.node, step), top);
                let result = self.result_of(&self.scoped.defops[defop], call.node);
                return self.becomes(result, out, call.node);
            }
            // A type is a hole, or two definitions have the same types (SIGN-03).
            _ => ANY,
        };
        debug_assert!(self.types.is_any(of));
        self.give_up(&[out]);
    }

    /// The program has no own sign for these types: one finding for the call, at the argument that is wrong. That
    /// is a collection beside the value, else the first whose type stands there in no row of the sign (TYPE-26),
    /// else, where they only do not fit together, the later (TYPE-27).
    fn no_sign(&mut self, call: &Call) -> Type {
        let codes = call
            .args
            .iter()
            .map(|&(of, _)| self.mismatch(FLOAT, of, MISFIT));
        let codes: Vec<&'static str> = codes.collect();
        let collection = codes.iter().position(|&code| code != MISFIT);
        let wrong = collection.or_else(|| self.not_there(call).first().copied());
        let k = wrong.unwrap_or(call.args.len() - 1);
        let (line, _) = self.blamed(call.args[k].1, MISFIT);
        self.report(codes[k], line);
        let args: Vec<Type> = call.args.iter().map(|&(of, _)| of).collect();
        self.give_up(&args);
        ANY
    }

    /// A number whose type is still open beside a value of a type of the program becomes a `Float` where the
    /// sign is written there with `Float` and not with `Int` (SIGN-06).
    fn expect_a_float(&mut self, call: &Call) {
        let [a, b] = call.args[..] else {
            return;
        };
        for (k, (of, node), (beside, _)) in [(0, a, b), (1, b, a)] {
            if !self.types.is_open(of) {
                continue;
            }
            let mut written = Vec::new();
            for (_, sign) in self.signs(call) {
                let other = self.declared(&sign.types[1 - k]);
                if self.types.are_same(other, beside) {
                    written.push(self.declared(&sign.types[k]));
                }
            }
            if written.contains(&FLOAT) && !written.contains(&INT) {
                self.expect(FLOAT, of, node, MISFIT);
            }
        }
    }

    /// A literal beside such a value that nothing fixes is an `Int` (NUM-08) before the others are, for what its
    /// sign then gives may fix another; but not yet one that may still become a `Float`, because such a call
    /// gives it or an open type stands beside it.
    pub(super) fn numbers_beside_signs(&mut self) {
        if !self.computed.iter().any(|of| of.2) {
            return;
        }
        loop {
            let (mut late, mut first) = (HashSet::new(), Vec::new());
            for (call, out, is_own) in self.computed.clone() {
                let mut open = Vec::new();
                for &(of, _) in &call.args {
                    open.extend(self.types.open(of));
                }
                let is_number = |&v: &u32| self.types.is_number(Type::Var(v));
                match is_own {
                    true if !open.is_empty() => {
                        first.extend(open.into_iter().filter(is_number));
                        late.extend(self.types.open(out));
                    }
                    false if !open.iter().all(is_number) => late.extend(open),
                    _ => {}
                }
            }
            first.retain(|v| !late.contains(v));
            if first.is_empty() {
                return;
            }
            for v in first {
                self.types.unify(Type::Var(v), INT);
            }
            self.run_waiting();
        }
    }
}
