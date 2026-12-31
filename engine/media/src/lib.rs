//! What reads the pictures, films and sounds of a program that plays, what plays its sound (`87-files`), and what listens
//! for it, opens the cameras and the devices for MIDI (`86-devices`), and exchanges pictures over NDI (`99-ndi`): the part
//! of the engine that rests on the crates of ADR-0160, ADR-0173, ADR-0179 and ADR-0203.
//!
//! [`Files`] is given to the engine as its [`Media`]. `README.md` says which files it reads.

mod camera;
mod colours;
mod container;
mod device;
mod figure;
mod film;
mod font;
mod h264;
mod hap;
mod held;
mod later;
mod line;
mod microphone;
mod midi;
mod mixer;
mod ndi;
mod pictures;
mod places;
mod plan;
mod resample;
mod sound;
mod speaker;
mod still;
mod stream;

use std::num::NonZero;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use fugator::media::{
    Camera, Input, Instruments, Line, Media, Microphone, Opened, Opening, Outlet, Output, SECOND,
    Sending, Sight, Speaker, Synth,
};
use fugator::named::Named;
use fugator::typeface::Face;

/// Reads files, and opens the outputs for sound, the microphones, the cameras and the devices for MIDI of this computer, and
/// reaches the sources of NDI in its network.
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
  Model              FBX, and glTF 2.0 as .glb and as .gltf
  Font               TrueType and OpenType; what is written without one stands in Inter
and play gives the sound of the program to its AudioOut, a device of this computer, and an AudioIn
hears a microphone. A Camera sees with one of this computer, a MidiIn hears what is played on its
instruments, and a MidiOut plays on one. A Timecode hears LTC on a channel of a microphone, or MIDI
timecode from an instrument. An NdiIn takes in the pictures of a source of NDI in the network, and an
NdiOut sends pictures there; for both this computer needs the NDI Runtime, version 6, from
https://ndi.video (NDI® is a registered trademark of Vizrt NDI AB).";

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
            "Font" => font::font(of),
            "Model" => figure::figure(of),
            kind => Err(format!("no {kind} is read")),
        }
    }

    fn font(&self) -> Option<Face> {
        Some(font::brought_along())
    }

    fn speaks(&self, of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
        speaker::speaks(of)
    }

    fn listens(&self, of: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
        microphone::listens(of)
    }

    fn follows(&self, device: Option<&Named>, channel: u32) -> Result<Box<dyn Line>, String> {
        line::follows(device, channel)
    }

    fn looks(&self, of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        camera::looks(of)
    }

    fn receives(&self, of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        ndi::receives(of)
    }

    fn transmits(&self, of: &Sending<'_>) -> Result<Box<dyn Outlet>, String> {
        ndi::transmits(of)
    }

    fn is_played_on(&self, device: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        midi::is_played_on(device, false)
    }

    fn names_times(&self, device: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        midi::is_played_on(device, true)
    }

    fn plays_on(&self, device: &Named) -> Result<Box<dyn Synth>, String> {
        midi::plays_on(device)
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

/// Opens the first of these devices that can be opened (PLUG-02). If none can, the error says why not the first.
fn first<D, T>(of: &[D], mut opens: impl FnMut(&D) -> Result<T, String>) -> Result<T, String> {
    let mut problem = None;
    for device in of {
        match opens(device) {
            Ok(opened) => return Ok(opened),
            Err(why) => problem = problem.or(Some(why)),
        }
    }
    Err(problem.unwrap_or_default())
}

fn locked<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// These units of show time in seconds.
fn seconds(units: i128) -> f64 {
    let whole = units.div_euclid(SECOND);
    whole as f64 + units.rem_euclid(SECOND) as f64 / SECOND as f64
}

/// When the program read something: by the clock, in which tick of `show`, and after how many of them the island that read
/// it has its next tick.
#[derive(Clone, Copy, Debug)]
struct Read {
    at: Instant,
    tick: u64,
    every: u64,
}

impl Read {
    /// Whether the program does not need it any more: longer ago than this, and by four ticks of the island at least, as
    /// they may be slow.
    fn is_over(&self, least: Duration, now: Instant, tick: u64) -> bool {
        now.duration_since(self.at) > least && tick - self.tick > 4 * self.every
    }
}
