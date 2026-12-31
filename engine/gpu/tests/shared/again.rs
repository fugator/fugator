//! A GPU with which every tick begins again.

use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kept, Kernel, Outside, Refusal};
use fugator_gpu::Gpu;

/// A GPU that says of each tick that a drawing was wrong, and how many of these there were.
pub struct Again(pub Gpu, pub usize);

impl Device for Again {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.0.texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.0.keep(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.0.draw(drawing)
    }

    fn takes_channels(&self) -> bool {
        self.0.takes_channels()
    }

    fn draws(&self) -> bool {
        true
    }

    fn begins_a_tick(&mut self, can_begin_again: bool) {
        self.0.begins_a_tick(can_begin_again);
    }

    fn was_wrong(&mut self) -> bool {
        self.0.was_wrong();
        self.1 += 1;
        true
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.0.end_a_tick()
    }
}
