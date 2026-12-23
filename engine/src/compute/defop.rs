//! The calls of a `defop` (`52-defop`): the body with the values of the arguments (DEFOP-02) and
//! with cells of its own (DEFOP-03). A call with a raster lifts it (RASTER-31, `compute/raster.rs`).

use super::cells::Key;
use super::instances::Callee;
use super::{Task, Walk};
use crate::column::{Code, Data};

impl<'t> Walk<'t, '_> {
    /// A call begins once the arguments that are written are computed.
    pub(super) fn begin_call(
        &mut self,
        at: Key,
        defop: usize,
        args: &'t [usize],
        (branch, reader): (Option<usize>, Option<usize>),
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let missing = |k: usize| !self.scoped.is_default(k) && !self.has((instance, k), active);
        if args.iter().any(|&k| missing(k)) {
            return Ok(false);
        }
        let raster = |k: usize| matches!(self.computed((instance, k)).data, Data::Raster(_));
        let mut written = args.iter().filter(|&&k| !self.scoped.is_default(k));
        if written.any(|&k| raster(k)) {
            return self.begin_lifted(at, defop, args, active);
        }
        let (branch, reader) = self.context(instance, branch, reader);
        let callee = Callee {
            code: Code::Defop(defop),
            around: None,
            branch,
            reader,
        };
        self.begin_instance(at, callee, args, active)?;
        Ok(true)
    }

    pub(super) fn needs_of_call(&self, at: Key, args: &[usize], active: &[bool]) -> Vec<Task> {
        let (instance, _) = at;
        let needs = self.needs_of_the_texels(at);
        let needs = needs.or_else(|| self.needs_of_the_callee(at, active));
        needs.unwrap_or_else(|| {
            let args = args.iter().copied();
            let written = args.filter(|&k| !self.scoped.is_default(k));
            Task::each(instance, written, active)
        })
    }
}
