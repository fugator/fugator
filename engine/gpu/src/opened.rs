//! The GPU as the device of a command, which says on standard error what becomes of it.

use fugator::command::Opened;
use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};

use crate::Gpu;

/// The GPU, told on standard error. Without one nothing computes in its place (GPU-09).
pub fn open() -> Result<Opened, String> {
    open_telling(|line| eprintln!("{line}"))
}

/// The GPU, and to whom a line is told about each one that is passed over, the one that is taken, and why that is gone.
pub fn open_telling(tell: impl Fn(&str) + Send + 'static) -> Result<Opened, String> {
    let passed_over = |of: &str| tell(&format!("no use   {of}"));
    let gpu = Gpu::best(passed_over).map_err(|problem| {
        format!("{problem}, so nothing was computed; the program fugator computes on the CPU")
    })?;
    let in_software = match gpu.is_software() {
        true => ", which is software and no graphics card",
        false => "",
    };
    tell(&format!("device   {}{in_software}", gpu.name()));
    Ok(Box::new(Told(gpu, tell)))
}

/// A GPU that tells why it is gone: the answer has only that it is.
struct Told<T>(Gpu, T);

impl<T: Fn(&str)> Device for Told<T> {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let given = self.0.texels(kernel, sides, outside);
        if let Err(Refusal::Lost(why)) = &given {
            (self.1)(&format!("lost     {}: {why}", self.0.name()));
        }
        given
    }
}
