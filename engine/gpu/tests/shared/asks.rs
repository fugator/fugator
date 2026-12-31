//! A GPU that nobody lets begin a tick again.

use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kept, Kernel, Outside, Refusal};
use fugator_gpu::Gpu;

/// A GPU that has to say of each drawing at once whether the CPU has to do it: no tick begins again.
pub struct Asks(pub Gpu);

impl Device for Asks {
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

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.0.end_a_tick()
    }
}
