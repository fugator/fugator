//! The part of the engine that computes on the GPU (ADR-0119): it writes a computation as WGSL, runs
//! it on a device that wgpu finds, and reads the values back.
//!
//! It computes there only what the engine already computes on the CPU (ADR-0119 sentence 2), and the
//! tests in `tests/` compare the two. So far that is every `generate`, every operator, `select` and
//! `defop` that is lifted over rasters, and the body of a `for-each` over a pool on the GPU, with the
//! loops, the lists and the rasters in them: [`fugator::run_on`] with a [`Gpu`] runs a program and
//! leaves them to the GPU.

mod came;
mod card;
#[cfg(test)]
mod coarse;
mod compared;
mod gpu;
mod kernel;
mod lanes;
mod near;
mod opened;
mod parts;
mod pass;
mod shared;
mod trial;
mod watch;
mod wgsl;

pub use card::Travelled;
pub use compared::{Compared, Drawn};
pub use gpu::{Error, Gpu, first, wait};
pub use kernel::{Kernel, Step};
pub use lanes::{Kind, Lanes};
pub use near::near;
pub use opened::{open, open_telling, open_to_show};
pub use shared::{Host, Laid, Lost, Shared, wait_for, watched};
