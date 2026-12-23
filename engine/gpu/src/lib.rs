//! The part of the engine that computes on the GPU (ADR-0119): it writes a computation as WGSL, runs
//! it on a device that wgpu finds, and reads the values back.
//!
//! It computes there only what the engine already computes on the CPU (ADR-0119 sentence 2), and the
//! tests in `tests/` compare the two. So far that is every `generate`, and every operator, `select` and
//! `defop` that is lifted over rasters, with the loops, the lists and the rasters in them:
//! [`fugator::run_on`] with a [`Gpu`] runs a program and leaves its rasters to the GPU.

mod compared;
mod gpu;
mod kernel;
mod lanes;
mod watch;
mod wgsl;

pub use compared::Compared;
pub use gpu::{Error, Gpu};
pub use kernel::{Kernel, Step};
pub use lanes::{Kind, Lanes};
