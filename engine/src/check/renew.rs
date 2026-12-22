//! `reset-when` and `every-when` (`42-reset-when`, `44-every-when`): the condition, and the value
//! of the body, which is no function (FN-29). And `pulse-every` and `(entered?)` (`46-entered`),
//! which give a `Bool`.
//!
//! The reasons to stop here, which #373 asks:
//!
//! - [`RESET_CONDITION`]: a condition of a `reset-when` that is no `Bool`: no rule says it must
//!   be one, as IF-04 does for `if` and an example of EVERY-02 shows for `every-when`.
//! - [`RENEWED`]: in which line a finding stands where an `every-when` and its condition begin in
//!   two lines.
//! - [`RENEWED_CODE`]: as [`super::CODE_OF_A_FINDING`], where the value of a `reset-when` or
//!   `every-when` takes its type from a name.

use super::later::Later;
use super::types::Type;
use super::{Checker, Given, NUMBER_OF_FINDINGS, Node, UNSEEN, within};
use crate::scope::Role;

/// The reason to stop where no rule says what the checker reports on a `reset-when`, an
/// `every-when` or `(entered?)`.
pub(crate) const RENEWED: &str = "findings on reset-when, every-when and entered?";

/// The reason to stop where the condition of a `reset-when` is no `Bool`.
pub(super) const RESET_CONDITION: &str = "condition of reset-when";

/// The reason to stop where the model gives another code than a rule at the value of a
/// `reset-when` or `every-when`.
pub(super) const RENEWED_CODE: &str = "code of a finding at reset-when or every-when";

impl Checker<'_, '_> {
    /// A `pulse-every` or an `(entered?)`: a `Bool`, where it is written as one.
    pub(super) fn check_cue(&self, id: usize) -> Node {
        let given = match self.scoped.roles[id] {
            Role::Misused => Given::Spoiled(Some(Type::Bool)),
            _ => Given::Typed(Type::Bool),
        };
        Node { given, ..UNSEEN }
    }

    /// A `reset-when`, or an `every-when` where `every` holds.
    pub(super) fn check_renewing(
        &mut self,
        id: usize,
        every: bool,
        condition: usize,
        body: &[usize],
    ) -> Node {
        let line = self.line(id);
        let (last, before_last) = body.split_last().expect("a body has an expression");
        self.unit_before_last(before_last);
        let c = self.known[condition];
        let mut node = self.known[*last];
        for &k in before_last.iter().chain([&condition]) {
            node.take(self.known[k]);
        }
        if c.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let same_line = self.line(condition) == line && within(c.names, line);
        if !self.lifted_condition(condition, line, same_line) {
            self.renewing(every, line, c, same_line);
        }
        node.bare = false;
        node.chosen = node.named;
        node.renewed = true;
        if let Given::Typed(of) = node.given {
            // How many findings an `every` and its forms give where its body is a function, no
            // rule says beyond one.
            let code = "E-FUNKTION-01";
            self.later.push(Later::NoFunction { of, code, line });
        }
        node
    }

    /// The condition of a `reset-when` or an `every-when`. That it is a `Bool`, an example of
    /// EVERY-02 shows for `every-when`; no rule says it of `reset-when`.
    fn renewing(&mut self, every: bool, line: u32, c: Node, same_line: bool) {
        match self.now(c.given) {
            Given::Typed(Type::Bool) => {}
            Given::Typed(t @ Type::Var(_)) if every => {
                self.unify(t, Type::Bool);
            }
            Given::Typed(of @ Type::Var(_)) => self.later.push(Later::Reset { of }),
            Given::Typed(t) if every => {
                self.stranger(&[t]);
                self.fault("E-TYP-09", line);
                if !same_line {
                    self.unstated(RENEWED);
                }
            }
            Given::Typed(_) => self.unstated(RESET_CONDITION),
            _ => {
                self.passed_over = true;
                if c.given.any_type().is_some_and(|t| t != Type::Bool) {
                    self.unstated(if every {
                        NUMBER_OF_FINDINGS
                    } else {
                        RESET_CONDITION
                    });
                }
            }
        }
    }
}
