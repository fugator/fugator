//! Names, `let` and `do` (`30-names`).
//!
//! Only what the value of `main` and the cells need is computed (INCR-01, INCR-27): a binding when
//! its name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05).

use super::{Task, Walk};
use crate::column::Column;

impl Walk<'_, '_> {
    /// The expression that a use of a name reads.
    pub(super) fn expression(&self, used: usize) -> usize {
        self.scoped.bindings[self.scoped.uses[used].binding].expression
    }

    pub(super) fn compute_name(&self, instance: usize, used: usize, active: Vec<bool>) -> Column {
        Column {
            active,
            ..self.computed((instance, self.expression(used))).clone()
        }
    }

    pub(super) fn needs_of_a_body(
        &self,
        instance: usize,
        bound: &[usize],
        body: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let eager = bound.iter().filter(|&&k| self.scoped.eager[k]);
        let nodes = eager.chain(body.last()).copied();
        Task::each(instance, nodes, active)
    }

    /// The value of the last expression. The cell of a name runs with its `let` (PREV-03,
    /// PREV-04).
    pub(super) fn compute_body(
        &mut self,
        instance: usize,
        bound: &[usize],
        body: &[usize],
    ) -> Column {
        for &expression in bound {
            if let Some(name) = self.scoped.cell_of(expression) {
                let written = self.computed((instance, expression)).clone();
                self.written.push(((instance, name), written));
            }
        }
        self.value_of_body(instance, body).clone()
    }
}
