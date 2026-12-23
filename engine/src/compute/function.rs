//! `fn`, the values that are functions, and the calls of such a value (`50-fn`).

use super::cells::Key;
use super::instances::Callee;
use super::{LANES, Task, Walk};
use crate::column::{Code, Column, Data, Function};

impl Walk<'_, '_, '_> {
    /// A function value: its code, and where it stands (FN-03, FN-04).
    pub(super) fn compute_function(
        &self,
        (instance, id): Key,
        code: Code,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Vec<bool>,
    ) -> Column {
        let (branch, reader) = self.context(instance, branch, reader);
        let of = Function {
            code,
            instance,
            branch,
            reader,
            slower: self.slower(instance, id),
        };
        Column::new(Data::Function(vec![of; LANES]), active)
    }

    /// A call of the value of a name begins once that value and the arguments are computed.
    pub(super) fn begin_apply(
        &mut self,
        at: Key,
        used: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let Some(column) = self.column((instance, self.expression(used))) else {
            return Ok(false);
        };
        let Data::Function(of) = &column.data else {
            unreachable!("the checker calls only functions")
        };
        let of = of[0];
        let args = self.arguments(id);
        if args.iter().any(|&k| self.column((instance, k)).is_none()) {
            return Ok(false);
        }
        let callee = Callee {
            code: of.code,
            around: Some(of.instance),
            branch: of.branch,
            reader: of.reader,
            slower: of.slower,
        };
        self.begin_instance(at, callee, args, active)?;
        Ok(true)
    }

    pub(super) fn needs_of_apply(&self, at: Key, used: usize, active: &[bool]) -> Vec<Task> {
        let (instance, id) = at;
        self.needs_of_the_callee(at, active).unwrap_or_else(|| {
            let nodes = [self.expression(used)].into_iter();
            Task::each(
                instance,
                nodes.chain(self.arguments(id).iter().copied()),
                active,
            )
        })
    }
}
