//! The part of the engine that computes on the GPU (ADR-0119): it writes a computation as WGSL, runs
//! it on a device that wgpu finds, and reads the values back.
//!
//! It computes there only what the engine already computes on the CPU (ADR-0119 sentence 2), and the
//! tests in `tests/` compare the two. So far that is the eight operators over many values at once;
//! no program reaches the GPU yet.

mod gpu;
mod kernel;
mod lanes;
mod wgsl;

pub use gpu::{Error, Gpu};
pub use kernel::{Kernel, Step};
pub use lanes::{Kind, Lanes};
