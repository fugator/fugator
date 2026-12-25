//! `fugator`: the engine, which computes everything on the CPU.

use std::process::ExitCode;

use fugator::line::Engine;

fn main() -> ExitCode {
    let engine = Engine {
        name: "fugator",
        device: None,
        media: None,
    };
    engine.called()
}
