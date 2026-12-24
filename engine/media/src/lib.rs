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
use std::time::{Duration, Instant};

use fugator::media::{Media, Opened, Opening, Output, Speaker};

/// Reads files, and opens the outputs for sound of this computer.
#[derive(Debug, Default)]
pub struct Files {
    folders: pictures::Folders,
    films: film::Films,
}

/// For the help of the command.
const ABOUT: &str = "\
It reads
  Image, Images      PNG, JPEG and WebP
  Video              MP4 and MOV with H.264; MOV with HAP, HAP Alpha, HAP Q or HAP Q Alpha
  Sound              WAV, FLAC, MP3, Ogg with Vorbis, and AAC in MP4, M4A or ADTS, with one or two
                     channels; also beside a film
and play gives the sound of the program to its AudioOut, a device of this computer.";

impl Media for Files {
    fn about(&self) -> &'static str {
        ABOUT
    }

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

/// How often the program asks for the pictures of a film or a folder. What it read is kept for some ticks at least, also
/// where they are slow.
#[derive(Debug, Default)]
struct Pace {
    asked: Option<Instant>,
    slow: Duration,
}

impl Pace {
    /// A tick that is longer than this is a break.
    const LONGEST: Duration = Duration::from_secs(10);

    fn asks(&mut self, now: Instant) {
        let since = self.asked.map(|asked| now.duration_since(asked));
        // One tick may ask often, so a long time between two of them counts for some while.
        self.slow = self.slow.mul_f64(0.99);
        self.slow = self.slow.max(since.unwrap_or_default().min(Pace::LONGEST));
        self.asked = Some(now);
    }

    /// How long something is kept that is to be kept so long, but for four ticks at least.
    fn keeps(&self, least: Duration) -> Duration {
        least.max(4 * self.slow)
    }
}
