//! `(nothing)` and `send` (`62-effects`).
//!
//! What stands in an argument comes before the call (EFFECT-15), and else the text gives the order
//! (EFFECT-14): each effect is kept with the end of its `send`.

use super::cells::Key;
use super::{LANES, Walk};
use crate::Effect;
use crate::column::{Column, Data};
use crate::effect::{Goal, target_of};

/// An effect of a tick, with the end of the `send` it comes from.
pub(super) struct Act {
    end: usize,
    goal: Goal,
    effect: Effect,
}

/// The effects of a tick, in their order.
pub(super) fn in_order(mut acts: Vec<Act>) -> Vec<(Goal, Effect)> {
    acts.sort_by_key(|act| act.end);
    acts.into_iter().map(|act| (act.goal, act.effect)).collect()
}

impl Walk<'_, '_, '_> {
    pub(super) fn compute_nothing(&self, active: Vec<bool>) -> Column {
        Column::new(Data::Unit(vec![(); LANES]), active)
    }

    /// Sends what stands in it, in the one lane of a program without `for-each`.
    pub(super) fn compute_send(
        &mut self,
        (instance, id): Key,
        value: usize,
        goal: Goal,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let value = self.computed((instance, value));
        self.turn.fits(self.scoped, goal, value)?;
        let effect = Effect {
            target: target_of(self.tree, id).unwrap_or_default().to_string(),
            value: value.value(0),
        };
        let end = self.scoped.ends[id];
        self.acts.push(Act { end, goal, effect });
        Ok(self.compute_nothing(active))
    }
}
