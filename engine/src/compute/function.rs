//! `fn`, the values that are functions, and the calls of such a value (`50-fn`).

use super::cells::Key;
use std::collections::HashMap;
use std::sync::Arc;

use super::instances::{Callee, Context, INSTANCES, Lanes, MOST_INSTANCES, Types};
use super::late::{Arg, Late};
use super::{Task, Walk, both};
use crate::column::{Column, Data, Function, Mask, Origin};
use crate::scope::Role;

/// How many steps a call makes for each lane, in each of the functions it calls: what it compares
/// and copies there.
pub(super) const APPLIED: usize = 4;

/// The instance that computes what the lanes of a call give that call functions of one origin.
pub(super) struct Applied {
    of: Origin,
    pub(super) callee: usize,
    pub(super) lanes: Vec<bool>,
}

impl Walk<'_, '_, '_> {
    /// A function value: a `fn` or a bare name, and where it stands (FN-03, FN-04).
    pub(super) fn compute_function(
        &mut self,
        (instance, node): Key,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Mask,
    ) -> Column {
        let (branch, reader) = self.context(instance, branch, reader);
        let place = |context: Option<Context>| context.map(|(place, _)| place);
        let origin = Origin {
            node,
            instance,
            branch: place(branch),
            reader: place(reader),
            slower: place(self.slower(instance, node)),
        };
        let of = |lane| Function { origin, lane };
        Column::new(Data::Function((0..active.len()).map(of).collect()), active)
    }

    /// A call of the value of a name begins once that value and the arguments are computed.
    pub(super) fn begin_apply(
        &mut self,
        at: Key,
        used: usize,
        active: &Mask,
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let args = self.arguments(id);
        if !self.has_name(instance, used, active) {
            return Ok(false);
        }
        let Data::Function(functions) = self.read(instance, used).data else {
            unreachable!("the checker calls only functions")
        };
        let is_missing = |(k, &arg): (usize, &usize)| {
            let at = (instance, arg);
            if self.has(at, active) || !self.lacks_any {
                return !self.has(at, active);
            }
            let reads = functions.iter().zip(&**active);
            let reads = reads.map(|(&of, &on)| on && self.reads_as(of, k));
            let reads: Vec<bool> = reads.collect();
            !self.is_done(at, active) || reads.contains(&true) && !self.has(at, &reads)
        };
        if args.iter().enumerate().any(is_missing) {
            return Ok(false);
        }
        let given = self.given(instance, args, active);
        self.apply(at, &functions, given, active)?;
        Ok(true)
    }

    /// Calls these functions with these values of their parameters. Functions of one origin share
    /// an instance; a lane can have another than the next one where a loop gives it, which the one
    /// ends after fewer steps.
    pub(super) fn apply(
        &mut self,
        at: Key,
        functions: &[Function],
        given: Vec<impl Into<Arg>>,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let given: Vec<Arg> = given.into_iter().map(Into::into).collect();
        let mut parts = self.applied.remove(&at).unwrap_or_default();
        let done = self.apply_to(at, &mut parts, functions, &given, active);
        // Also what has begun when it comes to an end, so one can take it away.
        self.applied.insert(at, parts);
        done
    }

    fn apply_to(
        &mut self,
        at: Key,
        parts: &mut Vec<Applied>,
        functions: &[Function],
        given: &[Arg],
        active: &[bool],
    ) -> Result<(), &'static str> {
        let origins = parts.iter().map(|part| part.of).enumerate();
        let mut numbers: HashMap<Origin, usize> = origins.map(|(k, of)| (of, k)).collect();
        // Most often it is that of the lane before.
        let mut before: Option<(Origin, usize)> = None;
        let part_of = |(of, &a): (&Function, &bool)| {
            let next = numbers.len();
            let mut number = |of| *numbers.entry(of).or_insert(next);
            a.then(|| match before {
                Some((origin, k)) if origin == of.origin => k,
                _ => before.insert((of.origin, number(of.origin))).1,
            })
        };
        let part_of: Vec<Option<usize>> = functions.iter().zip(active).map(part_of).collect();
        if numbers.len() > MOST_INSTANCES {
            return Err(INSTANCES);
        }
        self.more_steps((1 + numbers.len()) * APPLIED * active.len())?;
        for k in 0..numbers.len() {
            let lanes: Vec<bool> = part_of.iter().map(|&of| of == Some(k)).collect();
            let Some(first) = lanes.iter().position(|&a| a) else {
                continue;
            };
            let callee = self.callee(functions, &lanes)?;
            let callee = match parts.get_mut(k) {
                Some(part) => {
                    super::add(&mut part.lanes, &lanes);
                    self.reach(part.callee, callee, &lanes);
                    part.callee
                }
                None => {
                    let callee = self.make(at, callee, active.len())?;
                    parts.push(Applied {
                        of: functions[first].origin,
                        callee,
                        lanes: lanes.clone(),
                    });
                    callee
                }
            };
            let mask: Mask = lanes.as_slice().into();
            let defaults = self.defaults_of(functions[first].origin.node);
            let defaults = defaults.into_iter();
            let defaults = defaults.filter_map(|default| self.default(default, &lanes));
            let given = given.iter().map(|arg| match arg {
                Arg::Now(column) => Column::in_lanes(column, &mask).into(),
                // There is only one lane.
                Arg::Late(late) => Arg::Late(Arc::clone(late)),
            });
            let given = given.chain(defaults.map(Arg::from));
            self.give(callee, given.collect::<Vec<_>>())?;
        }
        Ok(())
    }

    /// Lets this place call what these instances compute, each for all of these lanes.
    pub(super) fn compute_in(&mut self, at: Key, callees: Vec<usize>, lanes: &[bool]) {
        let (instance, _) = at;
        let parts = callees.into_iter().map(|callee| Applied {
            of: Origin {
                node: self.frames[&callee].base(),
                instance,
                branch: None,
                reader: None,
                slower: None,
            },
            callee,
            lanes: lanes.to_vec(),
        });
        let parts = parts.collect();
        self.applied.insert(at, parts);
    }

    /// What each of them gives.
    pub(super) fn given_in(&self, at: Key) -> Vec<Data> {
        let given = |part: &Applied| self.computed(self.result_of(part.callee)).data.clone();
        self.applied[&at].iter().map(given).collect()
    }

    /// The defaults of the operator whose bare name stands here: a call of the function names none of
    /// its keywords (FN-31).
    fn defaults_of(&self, node: usize) -> Vec<usize> {
        match self.scoped.roles[node] {
            Role::Bare { defop, .. } => {
                let defaults = &self.scoped.defops[defop].defaults;
                defaults.iter().copied().flatten().collect()
            }
            _ => Vec::new(),
        }
    }

    /// What the functions that this place calls have to compute for these lanes.
    pub(super) fn needs_of_the_applied(&self, at: Key, active: &[bool]) -> Vec<Task> {
        let parts = self.applied[&at].iter();
        let tasks =
            parts.flat_map(|part| self.tasks_of(part.callee, &both(active, &part.lanes).into()));
        tasks.filter(|task| task.active.contains(&true)).collect()
    }

    /// Whether each of the functions that this place calls has a value in all of these lanes.
    pub(super) fn has_applied(&self, at: Key, active: &[bool]) -> bool {
        let mut parts = self.applied[&at].iter();
        parts.all(|part| self.has(self.result_of(part.callee), &both(active, &part.lanes)))
    }

    /// What the functions that this place calls give, once they have computed it for these lanes.
    pub(super) fn applied(&self, at: Key, active: &[bool]) -> Column {
        let parts = &self.applied[&at];
        let given = |k: usize| self.computed(self.result_of(parts[k].callee));
        let on = |k: usize| both(active, &parts[k].lanes);
        let computed: Vec<usize> = (0..parts.len())
            .filter(|&k| on(k).contains(&true))
            .collect();
        let (&first, others) = computed.split_first().expect("a lane calls");
        let mut all = Column {
            active: active.into(),
            ..given(first).clone()
        };
        for &k in others {
            all = Column::select(&on(k), Some(given(k)), Some(&all), active);
        }
        all
    }

    /// The same, where a function is called in one lane and what it gives comes late.
    pub(super) fn late_of_the_applied(&self, at: Key) -> Option<Arc<Late>> {
        match &self.applied[&at][..] {
            [part] if part.lanes == [true] => {
                let (instance, node) = self.result_of(part.callee);
                self.frames[&instance].late(node).cloned()
            }
            _ => None,
        }
    }

    /// What a call of these functions, which have one origin in the lanes of `active`, computes
    /// there: only the lane they stand in is another one for each.
    pub(super) fn callee(
        &self,
        functions: &[Function],
        active: &[bool],
    ) -> Result<Callee, &'static str> {
        let first = active.iter().position(|&a| a).expect("a lane calls");
        let of = functions[first].origin;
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
                _ => match self.owner(of.instance, context.1).1 {
                    Some(lanes_there) => lanes(&|lane| lanes_there[lane]),
                    None => lanes(&|lane| lane),
                },
            };
            Some((context, lanes))
        };
        let frame = &self.frames[&of.instance];
        let (base, types) = match self.scoped.roles[of.node] {
            Role::Bare { defop, .. } => self.operator_at((of.instance, of.node), defop)?,
            _ => (of.node, Types::default()),
        };
        Ok(Callee {
            base,
            types,
            stateless: true,
            around: Some((of.instance, lanes(&|lane| lane))),
            branch: context(of.branch, frame.branch()),
            reader: context(of.reader, frame.reader()),
            slower: context(of.slower, frame.slower()),
            name: matches!(self.scoped.roles[of.node], Role::Bare { .. }).then_some(of.node),
            owed: self.owed_by(base, &self.defaults_of(of.node)),
        })
    }

    pub(super) fn needs_of_apply(&self, at: Key, used: usize, active: &Mask) -> Vec<Task> {
        let (instance, id) = at;
        if self.has_begun(at, active) {
            return self.needs_of_the_applied(at, active);
        }
        let nodes = [self.expression(used)].into_iter();
        let nodes = nodes.chain(self.arguments(id).iter().copied());
        Task::each(instance, nodes, active)
    }
}
