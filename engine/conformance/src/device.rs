//! A device for the comparison, and for the tests of the engine that compute a program in more than one
//! way (`../../tests/shared/device.rs`).

use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};

/// Computes the steps of a kernel on the CPU, texel by texel.
#[derive(Default)]
pub struct StepByStep {
    pub kernels: Vec<Kernel>,
}

impl Device for StepByStep {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.kernels.push(kernel.clone());
        let all = sides.iter().map(|&side| side as usize).product();
        let traced = kernel.trace(sides, outside, 0..all);
        match traced.not_finite.contains(&true) {
            true => Err(Refusal::NotFinite(traced.given.needed)),
            false => Ok(traced.given),
        }
    }
}
