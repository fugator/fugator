//! `fugator-gpu`: the engine with the commands of `fugator`, whose rasters and pools compute on a GPU.

use std::process::ExitCode;

use fugator::line::Engine;

fn main() -> ExitCode {
    let engine = Engine {
        name: "fugator-gpu",
        device: Some(fugator_gpu::open),
        media: None,
    };
    engine.called()
}
