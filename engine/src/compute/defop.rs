//! The calls of a `defop` (`52-defop`): the body with the values of the arguments (DEFOP-02) and
//! with cells of its own (DEFOP-03). The call of a method computes the body that the instance for
//! its type gives it (IFACE-11). A call with a raster lifts it (RASTER-31, `compute/raster.rs`).

use std::rc::Rc;

use super::cells::Key;
use super::instances::{Callee, Types};
use super::{Task, Walk};
use crate::column::Data;
use crate::part::FAULT;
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
        let Some((interface, number)) = of.method else {
            return Ok((of.node, types));
        };
        // Without an instance the checker has a finding or knows no type.
        let instances = &self.scoped.interfaces[interface].instances;
        let methods = types.of.first().and_then(|of| {
            // For a value on the GPU that of its texel (GPU-79).
            instances
                .get(of)
                .or_else(|| instances.get(of.off_the_gpu()))
        });
        let method = methods.and_then(|methods| methods[number]);
        let method = method.ok_or(FAULT)?;
        Ok((self.scoped.defops[method].node, types))
    }

    /// The type that this one is in this instance: a type variable stands for what the call of the
    /// operator around it fixed.
    pub(super) fn stands_for(&self, mut instance: usize, of: &Declared) -> Declared {
        let variable = match of {
            Declared::Variable(variable) => variable,
            Declared::List(of) => return Declared::List(Rc::new(self.stands_for(instance, of))),
            Declared::Option(of) => {
                return Declared::Option(Rc::new(self.stands_for(instance, of)));
            }
            Declared::Raster(raster, of) => {
                return Declared::Raster(*raster, Rc::new(self.stands_for(instance, of)));
            }
            _ => return of.clone(),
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
        let missing = |k: usize| !self.scoped.is_default(k) && !self.has((instance, k), active);
        if args.iter().any(|&k| missing(k)) {
            return Ok(false);
        }
        let raster = |k: usize| matches!(self.computed((instance, k)).data, Data::Raster(_));
        let mut written = args.iter().filter(|&&k| !self.scoped.is_default(k));
        // One whose parameters take rasters takes them whole (RASTER-31, RASTER-87).
        if self.typed.lifted.contains(&id) && written.any(|&k| raster(k)) {
            return self.begin_lifted(at, defop, args, active);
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
        let mut written = args.iter().filter(|&&k| !self.scoped.is_default(k));
        if self.typed.lifted.contains(&id) && written.any(|k| self.typed.gpu_values.contains_key(k))
        {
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
