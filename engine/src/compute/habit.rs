//! Which way the body of a `for-each` takes on the CPU: the walk computes it column by column, or the blocks
//! ([`super::blocks`]) compute it as a kernel, as [`super::pooled`] has it.
//!
//! Both give the same. The blocks are quicker where there is much to compute, for they stay close to the processor
//! and work on several threads. But they compute all of it, also what stands ([`super::stands`]), and to find out that
//! a body has no kernel takes time, too. So what the ticks before have found out decides.

use super::blocks::as_long_as;
use super::cells::Key;
use super::instances::lasts;
use super::kernel::Ready;
use super::{Walk, each::Each};
use crate::kernel::By;

/// How many steps ([`as_long_as`]) the kernel of a body has at least for all elements together: to make it takes about
/// as long as the walk needs for those.
const STEPS: usize = 1 << 18;

/// How many elements there are at least for each texel from which on a raster comes in blocks.
const ELEMENTS: usize = 4;

/// In how many lanes around it a `for-each` with state is at most: each has a kernel of its own, and what that gives
/// is written down for the elements of all.
const MOST_KERNELS: usize = 4;

/// In so many ticks the walk looks what stands: what one writes down, the next one compares.
const TO_LOOK: u32 = 2;

/// What stands in the elements took this part of the steps of their kernel at most: the blocks compute it again, some times
/// as fast as the walk.
const THAT_STAND: u64 = 2;

/// For so many ticks the blocks compute a body before the walk looks again, and then twice as long each time: a look
/// takes the time of a walk, and that shall not come in every second. For so many the walk does at most before the
/// blocks try again.
const LONG: u64 = 64;

/// What the ticks before have found out of the body of a `for-each`. It is no state: without it a tick only takes
/// longer.
#[derive(Clone, Copy, Default)]
pub(super) struct Habit {
    /// How many ticks the walk has looked what stands in the elements, and how many steps it took in all of them.
    looked: u32,
    saved: u64,
    /// Up to this tick the blocks compute the body without another look, and how often in a row a look has said so.
    in_blocks: u64,
    again: u32,
    /// How often in a row the blocks could not compute it, and up to which tick they do not try again.
    refused: u32,
    walks: u64,
}

impl Walk<'_, '_, '_> {
    /// Whether the blocks may compute the body for these elements in this tick.
    pub(super) fn comes_as_a_kernel(&mut self, at: Key, each: &Each) -> bool {
        let By::Cpu(blocks) = self.turn.by else {
            return false;
        };
        let (instance, id) = at;
        let elements = each.elements();
        // Those of each lane around have a kernel of their own.
        let kernels = each.lengths.iter().filter(|&&length| length > 0).count();
        let without = self.without_a_kernel.get(&id);
        if elements == 0
            || elements / kernels < blocks.from
            || each.is_over_events()
            || self.typed.units.contains(&id)
            || self.typed.stays.acts[id]
            || self.in_blocks == 0
            // Else the next tick that the walk computes would stop.
            || !self.has_room_for(id, elements)
            || without.is_some_and(|&without| elements as u128 <= without)
        {
            return false;
        }
        // At any price.
        if blocks.for_a_part == 0 {
            return true;
        }
        let has_state = self.scoped.state_of_elements[id] || self.cells.keeps;
        if elements / kernels < ELEMENTS.saturating_mul(blocks.from)
            || has_state && kernels > MOST_KERNELS
        {
            return false;
        }
        if !lasts(instance) {
            // Nobody would know in the next tick that its kernel was not worth it.
            return elements.saturating_mul(self.scoped.ends[id] - id) >= STEPS;
        }
        let ticks = self.cells.ticks;
        let mut habit = self.cells.habits.get(&at).copied().unwrap_or_default();
        if ticks < habit.walks {
            return false;
        }
        let may_stand = self.lets_stand && self.typed.stays.in_elements[id];
        let comes = !may_stand || ticks < habit.in_blocks || {
            let has_looked = habit.looked >= TO_LOOK;
            match has_looked {
                true => habit.saved = self.steps_that_stand_in(at),
                false => habit.looked += 1,
            }
            has_looked
        };
        self.cells.habits.insert(at, habit);
        comes
    }

    /// Whether it is worth it that the blocks compute this body for so many elements.
    pub(super) fn is_worth_blocks(&self, at: Key, of: &Ready, elements: usize) -> bool {
        let By::Cpu(blocks) = self.turn.by else {
            return false;
        };
        let saved = self.cells.habits.get(&at).map_or(0, |habit| habit.saved);
        blocks.for_a_part == 0
            || as_long_as(&of.kernel).saturating_mul(elements) >= STEPS
                && saved.saturating_mul(THAT_STAND) <= of.made.saturating_mul(elements as u64)
    }

    /// The blocks could compute the body, or they could not, or it was not worth it.
    pub(super) fn came_as_a_kernel(&mut self, at: Key, did: bool) {
        let ticks = self.cells.ticks;
        let Some(habit) = self.cells.habits.get_mut(&at) else {
            return;
        };
        if !did {
            habit.again = 0;
            habit.refused = habit.refused.saturating_add(1);
            let more = 1u64.checked_shl(habit.refused).unwrap_or(LONG);
            habit.walks = ticks + more.min(LONG);
            return;
        }
        (habit.refused, habit.walks) = (0, 0);
        if ticks >= habit.in_blocks {
            habit.looked = 0;
            habit.in_blocks = ticks + (LONG << habit.again);
            // Some hours.
            habit.again = (habit.again + 1).min(16);
        }
    }

    /// How many steps it took to compute what stands in the elements of this `for-each`, also in what they call.
    fn steps_that_stand_in(&self, at: Key) -> u64 {
        let mut steps = 0u64;
        let mut inside: Vec<usize> = self.cells.called_at(at).into_iter().collect();
        while let Some(instance) = inside.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            for (_, stood) in self.cells.stood.range(range) {
                steps = steps.saturating_add(stood.steps());
            }
            inside.extend(self.cells.calls(instance).map(|(_, callee)| callee));
        }
        steps
    }
}
