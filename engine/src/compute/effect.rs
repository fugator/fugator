//! `(nothing)`, `send` and what a `Save` does in a tick (`62-effects`).
//!
//! What stands in an argument comes before the call (EFFECT-15), and else the text gives the order
//! (EFFECT-14): each effect is kept with the end of its `send`; of two that end at one place the one
//! that lies in the other comes first. Those of an operator stand where it is called (EFFECT-15), and
//! those of a `for-each` come element by element (EFFECT-16): before that end stand the end of each
//! call and each `for-each` around the `send`, from outside, and which of its elements sends.

use std::cmp::Reverse;
use std::ops::Range;

use super::Walk;
use super::cells::Key;
use super::collections::Loop;
use super::each::Each;
use super::instances::TOP;
use super::reading::on_the_gpu;
use super::taken::sent;
use crate::check::LARGE_TYPES;
use crate::column::{Column, Data, Mask};
use crate::device::Shows;
use crate::effect::{Goal, fit_of, target_of};
use crate::finite::is_finite;
use crate::port::{MANY_LETTERS, MOST_IN_LETTERS};
use crate::{Effect, Step, Value};

/// Where an effect of a tick comes from: each call, `for-each` and `sequence` around its `send` with its
/// end, its node and the number of the element or of the step, and so the `send`.
pub(super) type Place = Vec<(usize, Reverse<usize>, usize)>;

/// What stands around a node.
enum Outside<'e> {
    /// The call of an operator.
    Call(usize),
    /// A `for-each`, its elements, and how many lanes it computes in.
    Each(usize, &'e Each, usize),
    /// A `sequence`, and the number of its step in the tick.
    Step(usize, usize),
}

/// An effect of a tick, and where it comes from.
pub(super) struct Act {
    place: Place,
    goal: Goal,
    /// The node whose value it is.
    node: usize,
    effect: Effect,
}

impl Act {
    /// Whether it stands behind this beginning of its place.
    pub(super) fn is_around(&self, around: &[(usize, Reverse<usize>, usize)]) -> bool {
        self.place.starts_with(around)
    }

    /// Whether it happens in this `sequence`, which stands behind this beginning of its place, in the step with this number
    /// or a later one.
    pub(super) fn is_a_step_from(
        &self,
        around: &[(usize, Reverse<usize>, usize)],
        sequence: usize,
        number: usize,
    ) -> bool {
        let step = self.place.strip_prefix(around).and_then(<[_]>::first);
        step.is_some_and(|&(_, Reverse(node), of)| node == sequence && of >= number)
    }
}

impl Walk<'_, '_, '_> {
    /// The effects of the tick, in their order. An output takes of a value that is not finite what a cell with a guard
    /// would (PORT-53, PORT-54); an event with such a number is not sent (PORT-55), and a `Save` of one does not happen
    /// (STORE-32).
    pub(super) fn leaving(&mut self) -> Result<Vec<(Goal, Effect)>, &'static str> {
        let mut acts = std::mem::take(&mut self.acts);
        acts.sort_by(|a, b| a.place.cmp(&b.place));
        let mut out: Vec<(Goal, Effect)> = Vec::with_capacity(acts.len());
        for act in acts {
            let Act {
                goal,
                node,
                mut effect,
                ..
            } = act;
            match goal {
                // They go out as they are, and nobody has to look at each number of a picture.
                Goal::Shown(_) | Goal::Told(_) | Goal::None => {}
                _ if is_finite(&effect.value) => {}
                Goal::Main(output) | Goal::Own(output) => {
                    if self.scoped.outside.outputs[output].events {
                        continue;
                    }
                    let before = out.iter().rev().find(|(to, _)| *to == goal);
                    let before = before.map(|(_, effect)| &effect.value);
                    match self.sent_to(output, &effect.value, before)? {
                        Some(value) => effect.value = self.as_it_lies(node, value)?,
                        None => continue,
                    }
                }
                Goal::Stored(_) => continue,
            }
            out.push((goal, effect));
        }
        Ok(out)
    }

    /// What goes out where this is sent to this output, which has sent the other value before in this tick.
    fn sent_to(
        &mut self,
        output: usize,
        value: &Value,
        before: Option<&Value>,
    ) -> Result<Option<Value>, &'static str> {
        let start = match self.scoped.outside.outputs[output].init {
            Some(init) => {
                self.walk(&[init])?;
                let start = self.column((TOP, init));
                start.map(|start| start.bring()).transpose()?;
                start.map(|start| start.data.clone())
            }
            None => None,
        };
        let last = before.or_else(|| self.turn.post.went(output));
        sent(value, last, start.as_ref(), &self.scoped.types)
    }

    /// The place of the effect of this node in each lane.
    pub(super) fn places(&self, (instance, id): Key, lanes: usize) -> Vec<Place> {
        let step = |node: usize, element: usize| (self.scoped.ends[node], Reverse(node), element);
        let mut places = vec![vec![step(id, 0)]; lanes];
        self.go_outward(instance, lanes, |outside, there| {
            let (node, order, number) = match outside {
                Outside::Call(call) => (call, None, 0),
                Outside::Each(each, of, lanes) => (each, Some(of.order(lanes)), 0),
                // The effects of a `sequence` stand where it stands, in the order in which it comes to its steps
                // (STEP-32).
                Outside::Step(sequence, number) => (sequence, None, number),
            };
            for (place, &lane) in places.iter_mut().zip(there) {
                let element = order.as_ref().map_or(number, |order| order[lane]);
                place.push(step(node, element));
            }
        });
        places.iter_mut().for_each(|place| place.reverse());
        places
    }

    /// Whether an effect of this tick comes from these nodes, which stand in the node `at`, in this
    /// lane.
    pub(super) fn acts_in(&self, at: Key, nodes: Range<usize>, lanes: &[bool]) -> bool {
        if self.acts.is_empty() {
            return false;
        }
        let places = self.places(at, lanes.len()).into_iter().zip(lanes);
        let mut places = places.filter(|&(_, &on)| on).map(|(place, _)| place);
        places.any(|place| {
            let around = &place[..place.len() - 1];
            self.acts.iter().any(|act| {
                let inside = act.place.strip_prefix(around).and_then(<[_]>::first);
                inside.is_some_and(|(_, Reverse(node), _)| nodes.contains(node))
            })
        })
    }

    /// The way to a node in each lane, from outside. Before that of a node in a function that stands outside of the element
    /// which computes it goes the way to that element: the function computes for each one on its own (FILE-96).
    pub(super) fn ways(&self, (instance, id): Key, lanes: usize) -> Vec<Vec<Step>> {
        let mut ways = vec![vec![Step::At(id)]; lanes];
        self.go_outward(instance, lanes, |outside, there| {
            let (node, steps) = match outside {
                Outside::Call(call) => (call, None),
                Outside::Each(each, of, lanes) => (each, Some(of.steps(lanes))),
                // The node of the `audio` says already in which step it stands.
                Outside::Step(..) => return,
            };
            for (way, &lane) in ways.iter_mut().zip(there) {
                way.extend(steps.iter().map(|steps| steps[lane].clone()));
                way.push(Step::At(node));
            }
        });
        ways.iter_mut().for_each(|way| way.reverse());
        let mut at = (instance, (0..lanes).collect::<Vec<_>>());
        while let Some((elements, there)) = self.element_around(at) {
            let frame = &self.frames[&elements];
            if !self.stands_within(instance, elements) {
                let around = self.ways((elements, frame.base()), frame.lanes());
                for (way, lane) in ways.iter_mut().zip(there) {
                    way.splice(0..0, around[lane].iter().cloned());
                }
                break;
            }
            // Its way is there already. What computes the `for-each` can stand elsewhere again.
            let Some((around, outer)) = frame.around() else {
                break;
            };
            at = (*around, there.iter().map(|&lane| outer[lane]).collect());
        }
        ways
    }

    /// Whether the code of this instance stands in that of the other one.
    fn stands_within(&self, instance: usize, other: usize) -> bool {
        let outward = |&at: &usize| {
            let frame = &self.frames[&at];
            let around = frame.around().map(|(around, _)| *around);
            around.or_else(|| frame.call().map(|(around, _)| around))
        };
        std::iter::successors(Some(instance), outward).any(|at| at == other)
    }

    /// The elements of the innermost `for-each` that computes these lanes of an instance, whichever functions and operators
    /// it calls for that, and which of them each lane belongs to.
    fn element_around(
        &self,
        (mut at, mut there): (usize, Vec<usize>),
    ) -> Option<(usize, Vec<usize>)> {
        loop {
            let frame = &self.frames[&at];
            if let Some(from) = frame.from() {
                // Each call of a loop can be one for an element of a list.
                let calls = self.loops.get(&from).and_then(Loop::lanes_of_the_calls);
                if let Some(calls) = calls {
                    there.iter_mut().for_each(|lane| *lane = calls[*lane]);
                }
                at = from.0;
                continue;
            }
            if let Some((around, _)) = frame.call() {
                at = around;
                continue;
            }
            let (around, outer) = frame.around()?;
            if frame.step().is_none() && self.loops.contains_key(&(*around, frame.base())) {
                return Some((at, there));
            }
            there.iter_mut().for_each(|lane| *lane = outer[*lane]);
            at = *around;
        }
    }

    /// Goes from this instance outward, over all that stands around it. `passes` gets for each lane at the beginning also
    /// the one it has come to.
    fn go_outward(
        &self,
        instance: usize,
        lanes: usize,
        mut passes: impl FnMut(Outside<'_>, &[usize]),
    ) {
        let mut there: Vec<usize> = (0..lanes).collect();
        let mut at = instance;
        loop {
            // A call computes in the lanes of the instance it stands in.
            if let Some((around, call)) = self.frames[&at].call() {
                passes(Outside::Call(call), &there);
                at = around;
                continue;
            }
            let Some((around, outer)) = self.frames[&at].around() else {
                break;
            };
            if let Some((sequence, number)) = self.frames[&at].step() {
                passes(Outside::Step(sequence, number), &there);
                at = *around;
                continue;
            }
            let each = self.frames[&at].base();
            if let Some(Loop::Each(of)) = self.loops.get(&(*around, each)) {
                passes(Outside::Each(each, of, outer.len()), &there);
            }
            for lane in &mut there {
                *lane = outer[*lane];
            }
            at = *around;
        }
    }

    pub(super) fn compute_nothing(&self, active: Mask) -> Column {
        Column::new(Data::Unit(vec![(); active.len()]), active)
    }

    /// Sends what stands in it, in each lane that computes.
    pub(super) fn compute_send(
        &mut self,
        at: Key,
        value: usize,
        goal: Goal,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let given = self.computed((instance, value));
        // A picture that stays where it is given is no message, and all who hold it share its texels.
        if !matches!((goal, &given.data), (Goal::Shown(_), Data::Raster(_))) {
            self.sent = self.sent.saturating_add(given.written());
        }
        if self.sent > MOST_IN_LETTERS {
            return Err(MANY_LETTERS);
        }
        let given = self.computed((instance, value));
        given.data.bring_in(&active)?;
        let target = target_of(self.tree, id).unwrap_or_default();
        let sinks = &self.scoped.outside.sinks;
        let shows = match goal {
            Goal::Shown(sink) => Some(sinks[sink].shows),
            _ => None,
        };
        let is_shown = shows.is_some_and(Shows::is_a_picture);
        let is_sent_out = matches!(shows, Some(Shows::Sent(_)));
        let fit = fit_of(self.tree, id).unwrap_or_default();
        let places = self.places(at, active.len()).into_iter().enumerate();
        let acts = places.filter(|&(lane, _)| active[lane]);
        let acts = acts.map(|(lane, place)| {
            Ok(Act {
                place,
                goal,
                node: value,
                effect: Effect {
                    target: target.to_string(),
                    value: self.as_it_lies(value, given.value(lane))?,
                    is_shown,
                    fit,
                    is_sent_out,
                },
            })
        });
        let acts: Vec<Act> = acts.collect::<Result<_, &'static str>>()?;
        self.acts.extend(acts);
        Ok(self.compute_nothing(active))
    }

    /// The value of this node with what lies on the GPU as that.
    fn as_it_lies(&self, node: usize, value: Value) -> Result<Value, &'static str> {
        Ok(match self.typed.on_the_gpu.get(&node) {
            Some(of) => on_the_gpu(value, of.as_ref().ok_or(LARGE_TYPES)?, &self.scoped.types),
            None => value,
        })
    }
}
