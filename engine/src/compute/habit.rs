//! Which way the body of a `for-each` takes on the CPU: the walk computes it column by column, or the blocks
//! ([`super::blocks`]) compute it as a kernel, as [`super::pooled`] has it.
//!
//! Both give the same. The blocks are quicker where there is much to compute, for they stay close to the processor
//! and work on several threads. But they compute all of it, also what stands ([`super::stands`]), and to find out that
//! a body has no kernel takes time, too. So what the ticks before have found out decides.

use super::blocks::as_long_as;
use super::cells::Key;
use super::instances::lasts;
use super::kernel::{MOST_MADE, Ready};
use super::{Walk, each::Each};
use crate::kernel::By;

/// How many steps ([`as_long_as`]) the kernel of a body has at least for all elements together: to make it takes about
/// as long as the walk needs for those.
const STEPS: usize = 1 << 18;

/// How many elements there are at least for each texel from which on a raster comes in blocks.
pub(super) const ELEMENTS: usize = 4;

/// In how many lanes around it a `for-each` with state is at most: each has a kernel of its own, and what that gives
/// is written down for the elements of all.
const MOST_KERNELS: usize = 4;

/// In so many ticks the walk looks what stands: what one writes down, the next one compares.
const TO_LOOK: u32 = 2;

/// What stands in the elements saves this part of the steps of their kernel at most: the blocks compute it again, but
/// each step in less time than the walk.
const THAT_STAND: u64 = 2;

/// For so many ticks the blocks compute a body before the walk looks again, and then twice as long each time: a look
/// takes the time of a walk, and that shall not come in every second. For so many the walk does at most before the
/// blocks try again.
const LONG: u64 = 64;

/// What the ticks before have found out of the body of a `for-each`. It is no state: without it a tick only takes
/// longer.
#[derive(Clone, Copy, Default)]
pub(super) struct Habit {
    /// How many ticks the walk has looked what stands in the elements, and how many steps that saved in the last one.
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
            || self.of_elements == 0
            // Else the next tick that the walk computes would stop.
            || !self.has_room_for(id, elements)
            || without.is_some_and(|&without| elements as u128 <= without)
        {
            return false;
        }
        if self.at_any_price() {
            return true;
        }
        let has_state = self.scoped.elements_hold(id) || self.cells.keeps;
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
                true => habit.saved = self.steps_saved_in(at),
                false => habit.looked += 1,
            }
            has_looked
        };
        self.cells.habits.insert(at, habit);
        comes
    }

    /// Whether the blocks compute what they compute in any case.
    fn at_any_price(&self) -> bool {
        matches!(&self.turn.by, By::Cpu(blocks) if blocks.for_a_part == 0)
    }

    /// Whether it is worth it that the blocks compute this body, whose elements lie in lanes around of these lengths,
    /// each with a kernel like this one.
    pub(super) fn is_worth_blocks(&self, at: Key, of: &Ready, lengths: &[usize]) -> bool {
        let elements: usize = lengths.iter().sum();
        let kernels = lengths.iter().filter(|&&length| length > 0).count();
        let saved = self.cells.habits.get(&at).map_or(0, |habit| habit.saved);
        self.at_any_price()
            || as_long_as(&of.kernel).saturating_mul(elements) >= STEPS.saturating_mul(kernels)
                && saved.saturating_mul(THAT_STAND)
                    <= of.made.min(MOST_MADE).saturating_mul(elements as u64)
    }

    /// How many steps the blocks may make in vain for so many elements ([`super::blocks::How`]). The walk computes a long
    /// loop of few elements for each of them alone, so that the blocks can take many times as long as it. What
    /// they have made up to then is as much as half of what all take without their loops.
    pub(super) fn idle_steps(&self, of: &Ready, elements: usize) -> Option<u64> {
        let all = as_long_as(&of.kernel).saturating_mul(elements) as u64;
        (!self.at_any_price()).then_some(all / 2)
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
        #[cfg(test)]
        tests::IN_BLOCKS.set(tests::IN_BLOCKS.get() + 1);
        (habit.refused, habit.walks) = (0, 0);
        if ticks >= habit.in_blocks {
            habit.looked = 0;
            habit.in_blocks = ticks + (LONG << habit.again);
            // Some hours.
            habit.again = (habit.again + 1).min(16);
        }
    }

    /// How many steps the walk has saved in the last tick by what stands in the elements of this `for-each`, also in
    /// what they call.
    fn steps_saved_in(&self, at: Key) -> u64 {
        let mut steps = 0u64;
        let mut inside: Vec<usize> = self.cells.called_at(at).into_iter().collect();
        while let Some(instance) = inside.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            for (_, stood) in self.cells.stood.range(range) {
                steps = steps.saturating_add(stood.saved(self.cells.ticks));
            }
            inside.extend(self.cells.calls(instance).map(|(_, callee)| callee));
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use fugator::kernel::Blocks;
    use fugator::{Outcome, Program, Recording, run_in_blocks};

    thread_local! {
        /// How often the blocks have computed the elements of a `for-each` on this thread.
        pub(super) static IN_BLOCKS: Cell<usize> = const { Cell::new(0) };
    }

    /// How often in so many ticks the blocks compute a `for-each`.
    fn in_blocks(ticks: usize, each: &str) -> usize {
        let text = format!(
            "(defop swings [(x Int) (t Float)] -> Float (smooth (sin (* t (float x))) 0.3))
             (defop goes-round [(x Int) (n Int) (rounds Int)] -> Float
               (float (fold 0 (range rounds) (fn [a k] (mod (+ (* a 7) k n x) 101)))))
             (let [n (+ (prev n 0) 1) t (float n)] {each})"
        );
        IN_BLOCKS.set(0);
        let outcome = run_in_blocks(
            &Program::new(&text),
            &Recording::ticks(ticks),
            Blocks::default(),
        );
        let gives = matches!(outcome, Outcome::Values { .. });
        assert!(gives, "{each}: {outcome:?}");
        IN_BLOCKS.get()
    }

    /// The blocks compute many elements in which there is much to do, as soon as the walk has looked what stands in
    /// them, and nothing else.
    #[test]
    fn the_blocks_compute_what_is_worth_it() {
        let ticks = 9;
        for each in [
            "(for-each [x (range 4000)] (swings x t))",
            "(for-each [x (range 4000)] (* (sin (* t (float x))) (cos t)))",
            "(for-each [x (range 4000)] (+ (swings x t) (goes-round x n 9)))",
            "(for-each [x (range 4000)] (+ (swings x t) (if (< x 99) (goes-round x n 300) 0.0)))",
        ] {
            let of = in_blocks(ticks, each);
            assert!((ticks - 3..=ticks).contains(&of), "{each}: {of}");
        }
        for each in [
            // Few elements, or little to do.
            "(for-each [x (range 400)] (swings x t))",
            "(for-each [x (range 4000)] (+ x n))",
            // Most of it stands.
            "(for-each [x (range 4000)] (+ (goes-round x 1 9) t))",
            // They act, or have no kernel.
            "(for-each [x (range 4000)] (do (when (< x n) (send x -> p)) (swings x t)))",
            "(for-each [x (range 4000)] (if (< 0.0 (swings x t)) \"a\" \"b\"))",
            // A long loop that only one of them needs.
            "(for-each [x (range 4000)] (+ (swings x t) (if (= x 9) (goes-round x n 3000) 0.0)))",
        ] {
            assert_eq!(in_blocks(ticks, each), 0, "{each}");
        }
    }

    /// Four lanes around with a kernel each, of which three have hardly an element.
    #[test]
    fn elements_in_unlike_many_lanes_are_worth_it_together() {
        let each = "(for-each [k (range 4)] (sum (for-each [x (range (if (= k (mod n 4)) 9000 1))]
                      (* (sin (* t (float x))) (cos (+ t (float x)))))))";
        assert!(in_blocks(9, each) > 3);
    }
}
