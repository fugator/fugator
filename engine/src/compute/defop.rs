//! The calls of a `defop` (`52-defop`): the body with the values of the arguments (DEFOP-02) and
//! with cells of its own (DEFOP-03).

use super::cells::Key;
use super::instances::Callee;
use super::{Task, Walk};
use crate::column::Code;

impl Walk<'_, '_, '_> {
    /// Whether this argument is a default, which stands in the definition (DEFOP-30).
    fn is_default(&self, defop: usize, arg: usize) -> bool {
        self.scoped.defops[defop].defaults.contains(&Some(arg))
    }

    /// A call begins once the arguments that are written are computed.
    pub(super) fn begin_call(
        &mut self,
        at: Key,
        defop: usize,
        args: &[usize],
        (branch, reader): (Option<usize>, Option<usize>),
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let missing = |k: usize| !self.is_default(defop, k) && self.column((instance, k)).is_none();
        if args.iter().any(|&k| missing(k)) {
            return Ok(false);
        }
        let (branch, reader) = self.context(instance, branch, reader);
        let callee = Callee {
            code: Code::Defop(defop),
            around: None,
            branch,
            reader,
            slower: self.slower(instance, id),
        };
        self.begin_instance(at, callee, args, active)?;
        Ok(true)
    }

    pub(super) fn needs_of_call(
        &self,
        at: Key,
        defop: usize,
        args: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        self.needs_of_the_callee(at, active).unwrap_or_else(|| {
            let args = args.iter().copied();
            let written = args.filter(|&k| !self.is_default(defop, k));
            Task::each(instance, written, active)
        })
    }
}
