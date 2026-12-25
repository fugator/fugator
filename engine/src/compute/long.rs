//! Long loops outside a GPU body (`64-collections`): a `fold`, an `iterate` or an `iterate-until` that makes
//! many rounds in few lanes. The walk makes a column for each node in each round, and most of its time goes
//! there. So the CPU computes such a loop as the kernel of one value for each lane, in blocks of one
//! ([`super::blocks`]), if its delegate has a kernel. Where that is not so, or it does not come to a value,
//! the walk makes the rounds and says why the engine stops, if it does.

use super::cells::Key;
use super::collections::Loop;
use super::kernel::Built;
use super::raster::InBlocks;
use super::{Task, Walk};
use crate::column::{Column, Data, Extent, Piece};
use crate::kernel::{Blocks, By};

/// How many parts of the program the making of the kernels of a loop looks at for each round at most: it goes
/// through all of a delegate, also what no round needs.
const FOR_A_ROUND: usize = 8;

/// How many rounds count for that at most where the loop can end before: most limits of an `iterate-until`
/// only keep it from never ending.
const MOST_ROUNDS: usize = 128;

/// How many steps of the blocks the walk counts for each of these parts, as it takes that long to look at one.
const FOR_A_PART: u64 = 1 << 11;

/// For how many parts a kernel counts beside those that its making looks at.
const A_KERNEL: u64 = 8;

/// How often such a loop begins again at most, since a round needs what is not computed yet.
const MOST_TIMES: usize = 8;

/// In how many lanes such a loop is at most: a kernel makes the rounds of one after those of the other, and
/// the walk makes them side by side, in hardly more time for many than for one.
const MOST_LANES: usize = 32;

/// A loop that is computed as a kernel for each of its lanes.
pub(super) struct Long {
    /// How many parts of the program the making of its kernels may still look at.
    to_look_at: usize,
    /// How often it may still begin again.
    times: usize,
    /// The value of each lane, as far as it is there.
    values: Vec<Option<Data>>,
    /// What the kernels need that is not computed yet.
    pub(super) needs: Vec<Task>,
}

impl Walk<'_, '_, '_> {
    /// Computes the loop at this node, whose arguments are these ones, as kernels, or goes on with that: what
    /// has become of it, none where the walk makes its rounds. In each lane it makes so many of them, or fewer
    /// if it can end before.
    pub(super) fn begin_long(
        &mut self,
        at: Key,
        nodes: &[usize],
        active: &[bool],
        most: &[usize],
        can_end_before: bool,
    ) -> Option<Loop> {
        let (instance, node) = at;
        let begun = self.loops.remove(&at);
        let lanes: Vec<usize> = (0..active.len()).filter(|&lane| active[lane]).collect();
        let rounds = lanes.iter().map(|&lane| most[lane]).max().unwrap_or(0);
        let without = self.without_a_kernel.get(&node);
        let blocks = match &self.turn.by {
            By::Cpu(blocks) => *blocks,
            By::Device(_) => Blocks::default(),
        };
        if lanes.len() > MOST_LANES
            || rounds / lanes.len().max(1) < blocks.rounds
            || without.is_some_and(|&without| rounds as u128 <= without)
            || self.in_blocks == 0
        {
            return None;
        }
        let one = Extent::of(&[1, 1]);
        // Whether it may take longer than the walk.
        let at_any_price = blocks.for_a_part == 0;
        let mut long = match begun {
            Some(Loop::Long(long)) => long,
            _ => Long {
                to_look_at: match at_any_price {
                    true => usize::MAX,
                    false if can_end_before => rounds.min(MOST_ROUNDS) * FOR_A_ROUND,
                    false => rounds.saturating_mul(FOR_A_ROUND),
                },
                times: match at_any_price {
                    true => usize::MAX,
                    false => MOST_TIMES,
                },
                values: vec![None; active.len()],
                needs: Vec::new(),
            },
        };
        long.needs.clear();
        for &lane in &lanes {
            if long.values[lane].is_some() {
                continue;
            }
            // What else has a kernel, such as a raster on a device, has nothing to do with this limit.
            let before = self.to_look_at.replace(long.to_look_at);
            let kernel = self.kernel_of_a_loop((instance, node), nodes, lane);
            let left = self.to_look_at.replace(before);
            let parts = (long.to_look_at - left) as u64 + A_KERNEL;
            long.to_look_at = left;
            self.in_blocks = self
                .in_blocks
                .saturating_sub(parts.saturating_mul(FOR_A_PART));
            let kernel = match kernel {
                Ok(Built::Kernel(kernel)) => kernel,
                Ok(Built::Needs(tasks)) => {
                    long.needs.extend(tasks);
                    continue;
                }
                Err(_) => {
                    self.without_a_kernel.insert(node, rounds as u128);
                    return None;
                }
            };
            match self.texels_in_blocks(&kernel, one, at_any_price) {
                InBlocks::Computed(value) => long.values[lane] = Some(value),
                InBlocks::Needs(tasks) => long.needs.extend(tasks),
                InBlocks::Never => return None,
            }
        }
        if !long.needs.is_empty() {
            long.times = long.times.checked_sub(1)?;
            return Some(Loop::Long(long));
        }
        // A lane that computes nothing gets a value of no meaning.
        let any = long.values.iter().flatten().next()?;
        let values = long.values.iter().map(|of| of.as_ref().unwrap_or(any));
        let pieces: Vec<Piece<'_>> = values.map(|of| (of, 0, 1)).collect();
        Some(Loop::Given(Column::new(
            Data::joined(&pieces),
            active.to_vec(),
        )))
    }
}
