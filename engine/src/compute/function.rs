//! `fn`, the values that are functions, and the calls of such a value (`50-fn`).

use super::cells::Key;
use super::instances::{Callee, Context, Lanes};
use super::{Task, Walk};
use crate::column::{Code, Column, Data, Function};

impl Walk<'_, '_> {
    /// A function value: its code, and where it stands (FN-03, FN-04).
    pub(super) fn compute_function(
        &self,
        instance: usize,
        code: Code,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Vec<bool>,
    ) -> Column {
        let (branch, reader) = self.context(instance, branch, reader);
        let of = |lane| Function {
            code,
            instance,
            lane,
            branch: branch.as_ref().map(|(branch, _)| *branch),
            reader: reader.as_ref().map(|(reader, _)| *reader),
        };
        Column::new(Data::Function((0..active.len()).map(of).collect()), active)
    }

    /// A call of the value of a name begins once that value and the arguments are computed.
    pub(super) fn begin_apply(
        &mut self,
        at: Key,
        used: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let args = self.arguments(id);
        if !self.has_name(instance, used, active)
            || args.iter().any(|&k| !self.has((instance, k), active))
        {
            return Ok(false);
        }
        let Data::Function(functions) = self.read(instance, used).data else {
            unreachable!("the checker calls only functions")
        };
        let callee = self.callee(&functions, active);
        self.begin_instance(at, callee, args, active)?;
        Ok(true)
    }

    /// What a call of these functions computes in the lanes of `active`. It is one function for all
    /// of them, as no form chooses between two (FN-05); only the lane it stands in is another one
    /// for each.
    pub(super) fn callee(&self, functions: &[Function], active: &[bool]) -> Callee {
        let first = active.iter().position(|&a| a).expect("a lane calls");
        let of = functions[first];
        // A lane that does not call reads what the first one has there.
        let lanes = |lane: &dyn Fn(usize) -> usize| -> Lanes {
            let of = functions.iter().zip(active);
            of.map(|(of, &a)| if a { lane(of.lane) } else { 0 })
                .collect()
        };
        // What is around the function where it stands, or around a call that leads there.
        let context = |context: Option<Key>, there: Option<&Context>| {
            let context = context?;
            let lanes = match there {
                Some((key, lanes_there)) if *key == context => lanes(&|lane| lanes_there[lane]),
                _ => lanes(&|lane| lane),
            };
            Some((context, lanes))
        };
        let frame = &self.frames[&of.instance];
        Callee {
            base: self.base_of(of.code),
            stateless: true,
            around: Some((of.instance, lanes(&|lane| lane))),
            branch: context(of.branch, frame.branch()),
            reader: context(of.reader, frame.reader()),
        }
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
