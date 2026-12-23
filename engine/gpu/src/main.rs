//! `fugator-gpu`: the engine with the commands of `fugator`, whose rasters and pools compute on a GPU.

use std::process::ExitCode;

use fugator::command::Opened;
use fugator::line::Engine;
use fugator_gpu::Gpu;

fn main() -> ExitCode {
    let engine = Engine {
        name: "fugator-gpu",
        device: Some(open),
    };
    engine.called()
}

/// The GPU, told on standard error. Without one nothing computes in its place (GPU-09).
fn open() -> Result<Opened, String> {
    let gpu = Gpu::best().map_err(|problem| format!("{problem}; fugator computes on the CPU"))?;
    let in_software = match gpu.is_software() {
        true => ", which is software and no graphics card",
        false => "",
    };
    eprintln!("device   {}{in_software}", gpu.name());
    Ok(Box::new(gpu))
}
