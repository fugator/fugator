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
use super::reading::on_the_gpu;
use crate::check::LARGE_TYPES;
use crate::column::{Column, Data};
use crate::device::Shows;
use crate::effect::{Goal, target_of};
use crate::part::FAULT;
use crate::port::{MANY_LETTERS, MOST_IN_LETTERS};
use crate::{Effect, Value};

/// Whether a `send` may give a value away that lies on the GPU, is an open question.
const FROM_THE_GPU: &str = "NR-204";

/// Where an effect of a tick comes from: each call, `for-each` and `sequence` around its `send` with its
/// end, its node and the number of the element or of the step, and so the `send`.
type Place = Vec<(usize, Reverse<usize>, usize)>;

/// An effect of a tick, and where it comes from.
pub(super) struct Act {
    place: Place,
    goal: Goal,
    effect: Effect,
}

/// The reason to stop where this is a value on the GPU without sides, or a pool there, or has one in it.
fn lies_on_the_gpu(value: &Value) -> Option<&'static str> {
    match value {
        Value::Raster { size, .. } => size.is_empty().then_some(FROM_THE_GPU),
        Value::Pool { on_the_gpu, .. } => on_the_gpu.then_some(FROM_THE_GPU),
        Value::List(values)
        | Value::Case {
            payload: values, ..
        } => values.iter().find_map(lies_on_the_gpu),
        Value::Record { fields, .. } => fields.iter().find_map(|(_, value)| lies_on_the_gpu(value)),
        // The model does not look into these two.
        Value::Pair(parts) => parts.iter().find_map(lies_on_the_gpu).and(Some(FAULT)),
        Value::Map(entries) => {
            let mut values = entries.iter().map(|(_, value)| value);
            values.find_map(lies_on_the_gpu).and(Some(FAULT))
        }
        _ => None,
    }
}

/// The effects of a tick, in their order.
pub(super) fn in_order(mut acts: Vec<Act>) -> Vec<(Goal, Effect)> {
    acts.sort_by(|a, b| a.place.cmp(&b.place));
    acts.into_iter().map(|act| (act.goal, act.effect)).collect()
}

impl Walk<'_, '_, '_> {
    /// The place of the effect of this node in each lane.
    fn places(&self, (instance, id): Key, lanes: usize) -> Vec<Place> {
        let step = |node: usize, element: usize| (self.scoped.ends[node], Reverse(node), element);
        let mut places = vec![vec![step(id, 0)]; lanes];
        // The lane of each in the instance the walk outward has come to.
        let mut there: Vec<usize> = (0..lanes).collect();
        let mut at = instance;
        loop {
            // A call computes in the lanes of the instance it stands in.
            if let Some((around, call)) = self.frames[&at].call() {
                places
                    .iter_mut()
                    .for_each(|place| place.push(step(call, 0)));
                at = around;
                continue;
            }
            let Some((around, outer)) = self.frames[&at].around() else {
                break;
            };
            // The effects of a `sequence` stand where it stands, in the order in which it comes to its steps
            // (STEP-32).
            if let Some((sequence, number)) = self.frames[&at].step() {
                let of = step(sequence, number);
                places.iter_mut().for_each(|place| place.push(of));
                at = *around;
                continue;
            }
            let each = self.frames[&at].base();
            if let Some(Loop::Each(of)) = self.loops.get(&(*around, each)) {
                let order = of.order(outer.len());
                for (place, lane) in places.iter_mut().zip(&there) {
                    place.push(step(each, order[*lane]));
                }
            }
            for lane in &mut there {
                *lane = outer[*lane];
            }
            at = *around;
        }
        for place in &mut places {
            place.reverse();
        }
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

    pub(super) fn compute_nothing(&self, active: Vec<bool>) -> Column {
        Column::new(Data::Unit(vec![(); active.len()]), active)
    }

    /// Sends what stands in it, in each lane that computes.
    pub(super) fn compute_send(
        &mut self,
        at: Key,
        value: usize,
        goal: Goal,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let from_the_gpu = match self.typed.on_the_gpu.get(&value) {
            Some(of) => Some(of.as_ref().ok_or(LARGE_TYPES)?),
            None => None,
        };
        self.turn.carries(goal)?;
        let given = self.computed((instance, value));
        // A picture that stays where it is given is no message, and all who hold it share its texels.
        if !matches!((goal, &given.data), (Goal::Shown(_), Data::Raster(_))) {
            self.sent = self.sent.saturating_add(given.written());
        }
        if self.sent > MOST_IN_LETTERS {
            return Err(MANY_LETTERS);
        }
        let value = self.computed((instance, value));
        value.data.bring_in(&active)?;
        let sent = |lane: usize| match from_the_gpu {
            Some(of) => on_the_gpu(value.value(lane), of, &self.scoped.types),
            None => value.value(lane),
        };
        let target = target_of(self.tree, id).unwrap_or_default();
        let sinks = &self.scoped.outside.sinks;
        let is_shown = matches!(goal, Goal::Shown(sink) if sinks[sink].shows == Shows::Picture);
        let places = self.places(at, active.len()).into_iter().enumerate();
        let acts = places.filter(|&(lane, _)| active[lane]);
        let acts: Vec<Act> = acts
            .map(|(lane, place)| Act {
                place,
                goal,
                effect: Effect {
                    target: target.to_string(),
                    value: sent(lane),
                    is_shown,
                },
            })
            .collect();
        let mut values = acts.iter().map(|act| &act.effect.value);
        if let Some(reason) = values.find_map(lies_on_the_gpu) {
            return Err(reason);
        }
        self.acts.extend(acts);
        Ok(self.compute_nothing(active))
    }
}
