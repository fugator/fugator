//! The calls of a `defop` (`52-defop`): the body with the values of the arguments (DEFOP-02) and
//! with cells of its own (DEFOP-03). The call of a method computes the body that the instance for
//! its type gives it (IFACE-11). A call with a raster lifts it (RASTER-31, `compute/raster.rs`).

use super::cells::Key;
use super::instances::{Callee, Types};
use super::{Task, Walk};
use crate::Lack;
use crate::column::{Column, Data};
use crate::part::{FAULT, HOLES};
use crate::scope::Declared;

impl<'t> Walk<'t, '_, '_> {
    /// The definition of the operator that a call or a bare name at this place takes, and what its
    /// type variables stand for there (TYPE-18): for a method the one of the instance for the type
    /// at the place of the type parameter (IFACE-11).
    pub(super) fn operator_at(
        &self,
        (instance, node): Key,
        defop: usize,
    ) -> Result<(usize, Types), &'static str> {
        self.operator_of(node, defop, |of| self.stands_for(instance, of))
    }

    /// Whether it is a call of a method, or its bare name, of which no type says yet which instance is meant: a hole
    /// leaves it open, and it has no value (HOLE-01).
    pub(super) fn lacks_its_instance(&self, at: Key, defop: usize) -> bool {
        self.scoped.defops[defop].method.is_some() && self.operator_at(at, defop).is_err()
    }

    pub(super) fn compute_call(&mut self, at: Key, active: Vec<bool>) -> Column {
        match self.called.contains_key(&at) {
            true => self.compute_called(at, active),
            false => self.fails(&active, &Lack::hole()),
        }
    }

    /// The same where this says what the types stand for that the call fixed.
    pub(super) fn operator_of(
        &self,
        node: usize,
        defop: usize,
        stands_for: impl Fn(&Declared) -> Declared,
    ) -> Result<(usize, Types), &'static str> {
        let of = &self.scoped.defops[defop];
        let fixed = self.typed.fixed.get(&node).into_iter().flatten();
        let types = Types {
            first: of.variables.start,
            of: fixed.map(stands_for).collect(),
        };
        if of.method.is_none() {
            return Ok((of.node, types));
        }
        // Without an instance the checker has a finding, or a hole leaves the type open.
        let method = self.scoped.method_at(defop, types.of.first());
        let method = method.ok_or(HOLES)?;
        Ok((self.scoped.defops[method].node, types))
    }

    /// The type that this one is in this instance: a type variable stands for what the call of the
    /// operator around it fixed.
    pub(super) fn stands_for(&self, mut instance: usize, of: &Declared) -> Declared {
        let variable = match of {
            Declared::Variable(variable) => variable,
            _ => return of.with_args(|part| self.stands_for(instance, part)),
        };
        loop {
            let frame = &self.frames[&instance];
            if let Some(of) = frame.types().get(*variable) {
                return of.clone();
            }
            match frame.around() {
                Some(&(around, _)) => instance = around,
                None => return Declared::Untyped,
            }
        }
    }

    /// A call begins once the arguments that are written are computed.
    pub(super) fn begin_call(
        &mut self,
        at: Key,
        defop: usize,
        args: &'t [usize],
        (branch, reader): (Option<usize>, Option<usize>),
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        // A default lies in the code of the operator, which another instance may not hold.
        let missing = |(k, &arg): (usize, &usize)| {
            !self.scoped.is_default(arg)
                && match self.lacks_any && !self.reads_the_argument(defop, k, arg) {
                    true => !self.is_done((instance, arg), active),
                    false => !self.has((instance, arg), active),
                }
        };
        if args.iter().enumerate().any(missing) {
            return Ok(false);
        }
        let raster = |k: usize| {
            let column = self.column((instance, k));
            column.is_some_and(|column| matches!(column.data, Data::Raster(_)))
        };
        let mut written = args.iter().filter(|&&k| !self.scoped.is_default(k));
        // One whose parameters take rasters takes them whole (RASTER-31, RASTER-87).
        if self.typed.lifted.contains(&id) && written.any(|&k| raster(k)) {
            return self.begin_lifted(at, defop, args, active);
        }
        if self.lacks_its_instance(at, defop) {
            return Ok(false);
        }
        let (branch, reader) = self.context(instance, branch, reader);
        let (base, types) = self.operator_at(at, defop)?;
        let callee = Callee {
            base,
            types,
            stateless: false,
            around: None,
            branch,
            reader,
            slower: self.slower(instance, id),
        };
        let given = self.given(instance, args, active);
        self.enter(at, callee, given, active)?;
        let written = args.iter().filter(|&&k| !self.scoped.is_default(k));
        let on_the_gpu = written.filter(|&k| self.typed.gpu_values.contains_key(k));
        let on_the_gpu: Vec<usize> = on_the_gpu.copied().collect();
        if self.typed.lifted.contains(&id) && !on_the_gpu.is_empty() {
            // Where a parameter `_` gets the only one and that lacks, the model takes the call for one on the CPU.
            let there: Vec<&Column> = (on_the_gpu.iter())
                .filter_map(|&k| self.column((instance, k)))
                .collect();
            let is_there = |lane: usize| there.iter().any(|column| column.active[lane]);
            if (0..active.len()).any(|lane| active[lane] && !is_there(lane)) {
                return Err(FAULT);
            }
            self.calls_on_the_gpu(at);
        }
        Ok(true)
    }

    pub(super) fn needs_of_call(&self, at: Key, args: &[usize], active: &[bool]) -> Vec<Task> {
        let (instance, _) = at;
        let needs = match self.generated.contains_key(&at) {
            true => self.needs_of_the_texels(at),
            false => self.needs_of_the_callee(at, active),
        };
        needs.unwrap_or_else(|| {
            let args = args.iter().copied();
            let written = args.filter(|&k| !self.scoped.is_default(k));
            Task::each(instance, written, active)
        })
    }
}
