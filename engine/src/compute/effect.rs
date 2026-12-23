//! `(nothing)` and `send` (`62-effects`).
//!
//! What stands in an argument comes before the call (EFFECT-15), and else the text gives the order
//! (EFFECT-14): each effect is kept with the end of its `send`. Those of a `for-each` come element by
//! element (EFFECT-16): before that end stand the end of each `for-each` around the `send`, from
//! outside, and which of its elements sends.

use super::Walk;
use super::cells::Key;
use super::collections::Loop;
use super::reading::on_the_gpu;
use crate::Effect;
use crate::column::{Column, Data};
use crate::effect::{Goal, target_of};

/// Where an effect of a tick comes from: the end of each `for-each` around its `send` with the number
/// of the element, and the end of the `send`.
type Place = Vec<(usize, usize)>;

/// An effect of a tick, and where it comes from.
pub(super) struct Act {
    place: Place,
    goal: Goal,
    effect: Effect,
}

/// The effects of a tick, in their order.
pub(super) fn in_order(mut acts: Vec<Act>) -> Vec<(Goal, Effect)> {
    acts.sort_by(|a, b| a.place.cmp(&b.place));
    acts.into_iter().map(|act| (act.goal, act.effect)).collect()
}

impl Walk<'_, '_, '_> {
    /// The place of the effect of this node in each lane.
    fn places(&self, (instance, id): Key, lanes: usize) -> Vec<Place> {
        let mut places = vec![vec![(self.scoped.ends[id], 0)]; lanes];
        // The lane of each in the instance the walk outward has come to.
        let mut there: Vec<usize> = (0..lanes).collect();
        let mut at = instance;
        while let Some((around, outer)) = self.frames[&at].around() {
            let each = self.frames[&at].base();
            if let Some(Loop::Each(of)) = self.loops.get(&(*around, each)) {
                let order = of.order(outer.len());
                for (place, lane) in places.iter_mut().zip(&there) {
                    place.push((self.scoped.ends[each], order[*lane]));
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
        let from_the_gpu = self.typed.on_the_gpu.contains(&value);
        let value = self.computed((instance, value));
        self.turn.fits(self.scoped, goal, value)?;
        let sent = |lane: usize| match from_the_gpu {
            true => on_the_gpu(value.value(lane)),
            false => value.value(lane),
        };
        let target = target_of(self.tree, id).unwrap_or_default();
        let places = self.places(at, active.len()).into_iter().enumerate();
        let acts = places.filter(|&(lane, _)| active[lane]);
        let acts: Vec<Act> = acts
            .map(|(lane, place)| Act {
                place,
                goal,
                effect: Effect {
                    target: target.to_string(),
                    value: sent(lane),
                },
            })
            .collect();
        self.acts.extend(acts);
        Ok(self.compute_nothing(active))
    }
}
