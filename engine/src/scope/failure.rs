//! `catch` and `try` (`88-failure`), which catch what fails (FAIL-26).

use super::{Context, Role, Step, Walk};

impl Walk<'_, '_> {
    /// `(catch e)` (FAIL-21). It is no context for `(entered?)` and no part of a place (FAIL-24); written otherwise it is
    /// `E-FORM-03` (FAIL-25).
    pub(super) fn catch_form(&mut self, node: usize, parts: &[usize], context: Context) {
        let &[caught] = parts else {
            return self.broken(node, "E-FORM-03", parts, context);
        };
        self.out.roles[node] = Role::Catch(caught);
        self.steps.push(Step::Leave(node));
        self.steps.push(Step::Enter(caught, context));
    }

    /// `(try e :else y)` and `(try e :hold start)`, which stand for a `match` over a `catch` (FAIL-22, FAIL-23); written
    /// otherwise they are `E-FORM-03` (FAIL-25).
    pub(super) fn try_form(&mut self, node: usize, parts: &[usize], context: Context) {
        match self.tree.is_a_rewrite(node) {
            true => self.rewrite(node, parts, context),
            false => self.broken(node, "E-FORM-03", parts, context),
        }
    }
}
