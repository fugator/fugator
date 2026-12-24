//! What reads the pictures, films and sounds of a program that plays, and what plays its sound (`87-files`): the part of
//! the engine that rests on the crates of ADR-0160.
//!
//! [`Files`] is given to the engine as its [`Media`]. `README.md` says which files it reads.

mod colours;
mod container;
mod film;
mod h264;
mod hap;
mod mixer;
mod pictures;
mod plan;
mod resample;
mod sound;
mod speaker;
mod still;

use std::num::NonZero;
use std::sync::{Mutex, MutexGuard, PoisonError};

use fugator::media::{Media, Opened, Opening, Output, Speaker};

/// Reads files, and opens the outputs for sound of this computer.
#[derive(Debug, Default)]
pub struct Files {
    folders: pictures::Folders,
    films: film::Films,
}

impl Media for Files {
    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String> {
        match of.kind {
            "Image" => pictures::image(of),
            "Images" => self.folders.images(of),
            "Video" => self.films.film(of),
            "Sound" => sound::sound(of),
            kind => Err(format!("no {kind} is read")),
        }
    }

    fn speaks(&self, of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        speaker::speaks(of)
    }
}

/// How many threads unpack at once: one processor is left for the ticks of the program.
fn threads() -> usize {
    let count = std::thread::available_parallelism().map_or(1, NonZero::get);
    count.saturating_sub(1).clamp(1, 4)
}

/// Does what crates from outside do. A broken file may find a fault in them, and then that is the reason why it is not
/// read.
fn guarded<T>(does: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(does));
    done.unwrap_or_else(|_| Err("what reads it broke off".to_string()))
}

fn locked<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
