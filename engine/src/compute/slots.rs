//! What a slot of a drawing (`77-draw`, `96-lettering`) gives for many values at once, as a kernel. On the CPU the blocks
//! (`blocks/`) compute it for all of them, on several threads; where they cannot say what it gives, the walk computes it in
//! parts. For the vertices of a mesh a device may do so (`corners.rs`).

use super::habit::ELEMENTS;
use super::kernel::Built;
use super::raster::{InBlocks, MOST_TEXELS};
use super::{Task, Walk};
use crate::column::{Data, Extent, Function};
use crate::kernel::{Field, Step};

/// Values that a slot gets, each lane of a raster of so many lanes to each side the one at its place in this direction.
pub(super) type Given<'d> = [(&'d Data, usize)];

/// What the blocks have come to with a slot.
pub(super) struct AtOnce {
    /// How many parts the making of its kernels may still look at.
    to_look_at: usize,
    /// What the slot needs from outside it that is not computed yet.
    pub(super) outside: Vec<Task>,
}

impl Walk<'_, '_, '_> {
    /// The blocks begin with a slot for so many lanes; none where they are not worth it or have no kernel for it.
    pub(super) fn begin_at_once(&self, slot: usize, lanes: usize) -> Option<AtOnce> {
        let blocks = self.turn.by.on_the_cpu();
        // For fewer the walk is quicker, as for the elements of a `for-each`.
        let from = blocks.from.saturating_mul(ELEMENTS);
        let without = self.without_a_kernel.get(&slot);
        let is_new = without.is_none_or(|&without| without < lanes as u128);
        let comes = is_new && lanes > 0 && lanes >= from && lanes <= MOST_TEXELS;
        comes.then(|| AtOnce {
            // Else to make the kernel takes longer than what it computes.
            to_look_at: lanes.checked_div(blocks.for_a_part).unwrap_or(usize::MAX),
            outside: Vec::new(),
        })
    }

    /// What the function that a slot has gives in all lanes of a raster with these sides, from the blocks.
    pub(super) fn slot_at_once(
        &mut self,
        (slot, function): (usize, Function),
        (given, sides): (&Given<'_>, [usize; 2]),
        is_on_the_gpu: bool,
        at_once: &mut AtOnce,
    ) -> Result<InBlocks, &'static str> {
        let size = Extent::of(&sides.map(|side| u32::try_from(side).unwrap_or(u32::MAX)));
        // What else has a kernel has nothing to do with this limit.
        let before = self.to_look_at.replace(at_once.to_look_at);
        let built = self.kernel_of_a_slot(function, given, Some(is_on_the_gpu));
        at_once.to_look_at = self.to_look_at.replace(before);
        let mut of = match built {
            Ok(Built::Kernel(of)) => of,
            Ok(Built::Needs(tasks)) => return Ok(InBlocks::Needs(tasks)),
            Err(_) => {
                self.without_a_kernel.insert(slot, size.texels());
                return Ok(InBlocks::Never);
            }
        };
        // Where there is no room for it the walk says so.
        let lanes = sides[0] * sides[1];
        if of.value.size().saturating_mul(lanes) > self.elements_left() {
            return Ok(InBlocks::Never);
        }
        of.ready.bring()?;
        Ok(self.texels_in_blocks(&of, size, true))
    }

    /// The kernel of a slot that gets these values: for a device, or for the CPU, which says then whether the slot lies on the
    /// GPU.
    pub(super) fn kernel_of_a_slot(
        &self,
        slot: Function,
        given: &Given<'_>,
        on_the_cpu: Option<bool>,
    ) -> Result<Built, &'static str> {
        let slot = self.outside(slot)?;
        self.built(|mut builder| {
            if let Some(is_on_the_gpu) = on_the_cpu {
                builder.for_a_device = false;
                builder.is_on_the_gpu = is_on_the_gpu;
            }
            let mut held = Vec::new();
            for &(of, direction) in given {
                let shape = builder.shape_of_all(of)?;
                let place = builder.push(Step::Place(Field::Px, direction))?;
                held.push(builder.element_at(&shape, place)?);
            }
            let body = builder.body(slot.clone(), held)?;
            let result = builder.result_of(body);
            builder.one_given_at(result, false)
        })
    }
}
