//! Own signs (`84-own-signs`): a `defop` that the program names `+`, `-`, `*` or `/` for types of its own.
//! What tells one from another `defop`, and the tree in which each call of one is a call of its own.

use std::collections::HashMap;

use crate::op::Op;
use crate::read::Tree;

/// The sign that a `defop` is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Sign {
    pub(crate) op: Op,
    /// The types of its parameters, as they are written.
    pub(crate) types: Vec<String>,
}

/// A `defop` with the name of a sign that is not written as its chapter says: whether it is an own sign, and
/// for which types, shows only the repair (FIND-12).
pub(crate) struct Unread;

impl Op {
    /// The operator that a program may write for types of its own (SIGN-01).
    pub(crate) fn of_a_sign(name: &str) -> Option<Op> {
        Op::of(name).filter(|op| {
            matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide)
        })
    }
}

impl Tree<'_> {
    /// The own sign that a form is, if it is one (SIGN-01): it has two parameters, as `-` also one, all
    /// positional, no variable of a type in their types, and one of these is a type of the program, as
    /// `is_own` says of the node of a type.
    pub(crate) fn sign(
        &self,
        node: usize,
        is_own: impl Fn(usize) -> bool,
    ) -> Option<Result<Sign, Unread>> {
        let children = self.call_of(node)?;
        let &[head, name, ..] = children else {
            return None;
        };
        let op = Op::of_a_sign(self.leaf(name)?).filter(|_| self.leaf(head) == Some("defop"))?;
        let written = self.is_a_defop(children);
        let Some(parameters) = written.then(|| self.parameters(children[2])).flatten() else {
            return Some(Err(Unread));
        };
        let count = parameters.len();
        let is_a_variable = |k: usize| {
            // One with a prefix is a type of a module (MOD-22).
            let name = self.name(k).filter(|name| !name.contains('/'));
            name.is_some_and(|name| name.starts_with(char::is_lowercase))
        };
        let fits = (count == 2 || count == 1 && op == Op::Subtract)
            && parameters.iter().all(|of| {
                of.keyword.is_none() && !(of.of..self.end(of.of)).any(is_a_variable)
            });
        (fits && parameters.iter().any(|of| is_own(of.of))).then(|| {
            let types = parameters.iter().map(|of| self.text(of.of)).collect();
            Ok(Sign { op, types })
        })
    }
}

/// The calls of own signs: for a call and the number of one of its steps from the left, which form on the top
/// level is the sign. `(- a)` has one step, `(+ a b c)` two: `(+ (+ a b) c)` (LIB-03).
pub(crate) type Calls = HashMap<(usize, usize), usize>;
