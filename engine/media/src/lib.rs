//! What reads the pictures, films and sounds of a program that plays, and what plays its sound (`87-files`): the part of
//! the engine that rests on the crates of ADR-0160.
//!
//! [`Files`] is given to the engine as its [`Media`]. `README.md` says which files it reads.

mod colours;
mod pictures;
mod still;

use std::num::NonZero;

use fugator::media::{Media, Opened, Opening, Output, Speaker};

/// Reads files, and opens the outputs for sound of this computer.
#[derive(Debug, Default)]
pub struct Files {
    folders: pictures::Folders,
}

impl Media for Files {
    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String> {
        match of.kind {
            "Image" => pictures::image(of),
            "Images" => self.folders.images(of),
            kind => Err(format!("no {kind} is read")),
        }
    }

    fn speaks(&self, _of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        Err("no sound is played".to_string())
    }
}

/// How many threads unpack at once: one processor is left for the ticks of the program.
fn threads() -> usize {
    let count = std::thread::available_parallelism().map_or(1, NonZero::get);
    count.saturating_sub(1).clamp(1, 4)
}
