//! `if` (`35-if`): the form and its two branches (FORM-01, IF-01).
//!
//! The reason to stop here, which #362 asks: [`FINDINGS_ON_PREV_AND_IF`], in which line a
//! finding stands, where an `if` or a `prev` and what stands in it begin in two lines, and what is
//! found in an `if` not written as one.

use super::{Context, Role, Step, Walk};
use crate::check::FINDINGS_ON_PREV_AND_IF;
use crate::leaf::{self, Kind};

impl Context {
    /// The context that this branch is, in this one.
    pub(super) fn in_a_branch(self, branch: usize) -> Context {
        Context {
            branch: Some(branch),
            reader: None,
            through: Some(branch),
            rests: true,
            ..self
        }
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// An `if` has its condition and two branches (IF-01); every one is read (IF-03).
    pub(super) fn condition_form(&mut self, node: usize, children: &[usize], context: Context) {
        let items = &children[1..];
        if let &[condition, then, otherwise] = items {
            self.out.roles[node] = Role::If {
                condition,
                then,
                otherwise,
            };
            self.one_line(node, items);
            self.steps.push(Step::Leave(node));
            self.branch(otherwise, context);
            self.branch(then, context);
            self.steps.push(Step::Enter(condition, context));
            return;
        }
        self.broken(node, "E-FORM-02");
        self.one_line(node, items);
        // No rule says what the checker reports in an `if` that is not written as one; only
        // where it holds values alone, and a `Bool` first, there is nothing it could report.
        let plain = items.iter().enumerate().all(|(k, &item)| {
            self.leaf(item).is_some_and(|text| match leaf::kind(text) {
                Kind::Bool => true,
                Kind::Number | Kind::String | Kind::Keyword => k > 0,
                _ => false,
            })
        });
        if !plain {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
    }

    /// Enters a branch of an `if` (ENTER-02).
    pub(super) fn branch(&mut self, branch: usize, context: Context) {
        let inside = context.in_a_branch(branch);
        self.steps.push(Step::Enter(branch, inside));
    }

    /// Stops where a finding on this form has no sure line: its parts begin in other lines.
    pub(super) fn one_line(&mut self, node: usize, parts: &[usize]) {
        let broken = matches!(self.out.roles[node], Role::Broken);
        if broken && parts.iter().any(|&k| self.line(k) != self.line(node)) {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
    }
}
