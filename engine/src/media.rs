//! What reads the pictures, films, sounds and fonts of a program that plays, what plays its sound and what listens for
//! it, and what opens the cameras and the devices for MIDI. The engine itself has none, as that takes crates from
//! outside (ADR-0160 sentence 3, ADR-0173 sentence 3, ADR-0203 sentence 3): `engine/media/` brings one, and without it such a file is as one
//! that no one can read, and such a device as one that is not there.

use std::fmt::Debug;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::medium::{Fit, Medium, Placed};
use crate::named::Named;
use crate::pan;
use crate::picture::Picture;
use crate::typeface::Face;

/// How many units of show time a second has.
pub const SECOND: i128 = crate::island::SECOND;

/// Reads such files, plays sound and listens.
pub trait Media: Debug + Send + Sync {
    /// Which files it reads and what it does with sound, for the help of the command: lines of up to 100 characters.
    fn about(&self) -> &'static str;

    /// Reads what stands there, or says why it cannot. What the first tick may show is unpacked then (FILE-40). Several
    /// threads read at once.
    fn opens(&self, of: &Opening<'_>) -> Result<Opened, String>;

    /// The font that it brings along for each text that names none (LETTER-02); without one the engine sets such a text in
    /// the test font of the model, whose signs are boxes.
    fn font(&self) -> Option<Face> {
        None
    }

    /// Opens an output for sound, or says why that is not possible.
    fn speaks(&self, of: &Output<'_>) -> Result<Box<dyn Speaker>, String>;

    /// Opens a microphone, or says why that is not possible.
    fn listens(&self, of: &Input<'_>) -> Result<Box<dyn Microphone>, String>;

    /// Opens a channel of a sound input, counted from 0, for a timecode, or says why that is not possible (TC-12).
    fn follows(&self, _device: Option<&Named>, _channel: u32) -> Result<Box<dyn Line>, String> {
        Err("this program hears no sound".to_string())
    }

    /// Opens a camera, or says why that is not possible.
    fn looks(&self, of: &Sight<'_>) -> Result<Box<dyn Camera>, String>;

    /// Receives the pictures of a source of NDI: of the first one that this means, in the order of their names and without
    /// what this program sends itself (NDI-04 to NDI-06). Or it says why that is not possible.
    fn receives(&self, _of: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
        Err(format!("nothing here reaches {NDI}"))
    }

    /// Begins to send pictures over NDI, or says why that is not possible.
    fn transmits(&self, _of: &Sending<'_>) -> Result<Box<dyn Outlet>, String> {
        Err(format!("nothing here reaches {NDI}"))
    }

    /// Opens the instruments for MIDI that this means, or all of them, or says why that is not possible.
    fn is_played_on(&self, device: Option<&Named>) -> Result<Box<dyn Instruments>, String>;

    /// Opens the same for a timecode: of these, [`Midi::Whole`] may come only here.
    fn names_times(&self, device: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
        self.is_played_on(device)
    }

    /// Opens the first device that takes MIDI of those that this means, or says why that is not possible.
    fn plays_on(&self, device: &Named) -> Result<Box<dyn Synth>, String>;
}

/// A source that is to be read.
#[derive(Clone, Copy, Debug)]
pub struct Opening<'o> {
    /// `Image`, `Images`, `Video`, `Sound`, `Font` or `Model`.
    pub kind: &'static str,
    /// The name of the source in the program.
    pub source: &'o str,
    /// The file, or the folder of an `Images`: what it is known by. It is opened through `lies`.
    pub path: &'o Path,
    pub lies: &'o Arc<dyn Lies>,
    /// The files that lie in the folder itself, under the names that they have on the disk and in the order of their
    /// places (FILE-31, FILE-33).
    pub files: &'o [String],
    /// How large the raster is on which its pictures are to lie, if that is known; none where each is as large as in
    /// its file.
    pub size: Option<[u32; 2]>,
    pub fit: Fit,
    /// Whether it begins again at its end (FILE-05).
    pub loops: bool,
    /// The clock by which a film goes that the program reads without a time (FILE-02).
    pub show: Option<&'o Show>,
    /// Whether the file has come anew while the program shows the one before it.
    pub is_again: bool,
}

/// How long the show goes on. All that have it see when it begins.
#[derive(Clone, Debug, Default)]
pub struct Show(Arc<Mutex<Begins>>);

/// When a show begins, and with which time: with another one than 0 where it goes on after one before.
#[derive(Clone, Copy, Debug, Default)]
struct Begins {
    at: Option<Instant>,
    time: Duration,
}

impl Show {
    fn known(&self) -> MutexGuard<'_, Begins> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// It began then.
    pub fn begins(&self, at: Instant) {
        self.known().at = Some(at);
    }

    /// It begins with this time.
    pub(crate) fn goes_on(&self, time: Duration) {
        self.known().time = time;
    }

    /// It has this time at this instant.
    pub(crate) fn is_at(&self, time: Duration, now: Instant) {
        let at = Some(now);
        *self.known() = Begins { at, time };
    }

    /// Its time at this instant; none before it has begun.
    pub fn time(&self, now: Instant) -> Option<Duration> {
        let Begins { at, time } = *self.known();
        Some(time + now.saturating_duration_since(at?))
    }
}

/// Where a source lies. Whoever reads from it, also later, opens it here each time.
pub trait Lies: Debug + Send + Sync {
    /// Opens the file, or the one of this name in the folder. Where a program may read only what lies in its own folder,
    /// that is asked each time, as a link that leads out of it may come there while the program plays.
    fn opens(&self, name: Option<&str>) -> io::Result<File>;

    /// Opens the file with this name that lies beside this one, such as a picture on a figure.
    fn beside(&self, name: &str) -> io::Result<File>;
}

/// A place that every program may read.
impl Lies for PathBuf {
    fn opens(&self, name: Option<&str>) -> io::Result<File> {
        match name {
            Some(name) => File::open(self.join(name)),
            None => File::open(self),
        }
    }

    fn beside(&self, name: &str) -> io::Result<File> {
        File::open(self.with_file_name(name))
    }
}

/// What was read.
#[derive(Clone, Debug)]
pub struct Opened {
    pub medium: Medium,
    /// The files of a folder that no one can read, each with the reason (FILE-32); of a figure what does not arrive as it
    /// stands in its file, each with what became of it.
    pub unreadable: Vec<(String, String)>,
}

/// NDI where a person reads of it, with whose mark it is and where to find it (ADR-0203).
pub const NDI: &str = "NDI (NDI® is a registered trademark of Vizrt NDI AB, https://ndi.video)";

/// Why a device is not there that neither opens nor says why.
pub const NO_ANSWER: &str = "it does not answer";

/// An `AudioOut` as the program declares it.
#[derive(Clone, Copy, Debug)]
pub struct Output<'o> {
    /// What stands behind `:device`; none for the one that the system takes.
    pub device: Option<&'o Named>,
    /// One or two.
    pub channels: u16,
    /// Samples in a second.
    pub rate: u32,
}

/// An output for sound that is open. When it is dropped, what sounds there ends as a voice does (FILE-12).
pub trait Speaker: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// What a tick gives it. It comes in the order of the ticks, and also late.
    fn plays(&mut self, tick: Played);

    /// The samples that an island has computed for it from one tick of `show` to the next (DEVICE-76). They come in
    /// their order, and also late.
    fn samples(&mut self, samples: Samples);

    /// Why it does not play any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// An `AudioIn` as the program declares it.
#[derive(Clone, Copy, Debug)]
pub struct Input<'i> {
    /// What stands behind `:device`; none for the one that the system takes.
    pub device: Option<&'i Named>,
    /// One or two.
    pub channels: u16,
    /// Samples in a second.
    pub rate: u32,
}

/// A microphone that is open, or whatever else gives sound.
pub trait Microphone: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// How many samples it hears in a second; that may be others than the program asks for.
    fn rate(&self) -> u32;

    /// How many samples it hands on at once, at most.
    fn at_once(&self) -> usize;

    /// What it has heard since it was asked last, with a sample for each channel, twice the same where it has one.
    fn hears(&mut self) -> Vec<[f32; 2]>;

    /// What an island in the clock of samples reads of it for this time (DEVICE-20): a sample for each, with one for the
    /// left and one for the right as above, and silence where it has heard nothing. They come a little later than it heard
    /// them, as late as it takes, and it is asked for them after [`Microphone::hears`], the next ones in each tick of
    /// `show`. Islands of the same rate and the same block hear the same at the same time.
    fn samples(&mut self, of: Stretch) -> Vec<[f32; 2]>;

    /// Why it hears nothing any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// A channel of a sound input that is open.
pub trait Line: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// How many samples it hears in a second.
    fn rate(&self) -> u32;

    /// What it has heard since it was asked last, in its order.
    fn hears(&mut self) -> Vec<Heard>;

    /// Why it hears nothing any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// Samples that follow each other without a gap, and those of the time before.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub samples: Vec<f32>,
    /// When the last of them was heard.
    pub ended: Instant,
}

/// The time of ticks that follow each other in an island in the clock of samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    /// How long after the begin of the run the first of them lies, in units of show time.
    pub at: i128,
    /// How many of them last a second.
    pub rate: u32,
    pub count: usize,
    /// How many of them the island computes at once.
    pub block: usize,
}

/// A `Camera` as the program declares it.
#[derive(Clone, Copy, Debug)]
pub struct Sight<'s> {
    /// What stands behind `:device`; none for the one that the system takes.
    pub device: Option<&'s Named>,
    /// How large its pictures are for the program (DEVICE-35).
    pub size: [u32; 2],
    /// How many pictures it is to deliver in a second, if the program says so.
    pub rate: Option<f32>,
}

/// A camera that is open.
pub trait Camera: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// The newest picture that has come since it was asked last, on a raster as large as the program says: it fills that,
    /// and what stands over is cut off (DEVICE-36).
    fn sees(&mut self) -> Option<Arc<Placed>>;

    /// Why it sees nothing any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// An `NdiOut` as the program declares it.
#[derive(Clone, Copy, Debug)]
pub struct Sending<'s> {
    /// How other programs see it (NDI-10).
    pub name: &'s str,
    /// How large the pictures are that go out (NDI-11).
    pub size: [u32; 2],
    /// How many go out in a second, more than none (NDI-12).
    pub rate: f64,
}

/// An `NdiOut` that is open. It sends the picture that it shows again and again, also where nothing new comes; before the
/// first one and while `Panic` is on that is a transparent one (NDI-12, NDI-16, NDI-17).
pub trait Outlet: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// It shows this picture from now on, whatever its size. That does not wait until it is out.
    fn shows(&mut self, picture: Picture);

    /// `Panic` is on, or no longer.
    fn is_put_out(&mut self, is_dark: bool);

    /// Why it does not send any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// The instruments that a `MidiIn` stands for.
pub trait Instruments: Send {
    /// What they are, for a person.
    fn says(&self) -> String;

    /// What has come from them since it was asked last, in its order.
    fn hears(&mut self) -> Vec<Midi>;

    /// Why none of them is there any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// How long a [`Synth`] can take until it knows that it is gone. What it was given in that time may not have arrived.
pub const NOTICED: Duration = Duration::from_millis(500);

/// What comes from an instrument. Each has a number of its own as long as it is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Midi {
    /// A message of three bytes: what it is and on which channel, and two numbers.
    Message { from: u32, bytes: [u8; 3] },
    /// This one is gone, while another one is still there (DEVICE-26).
    Gone { from: u32 },
    /// A message for a quarter of a picture of a timecode, with what stands behind its first byte, and when it came.
    Quarter { from: u32, says: u8, at: Instant },
    /// A message that names a whole time of a timecode at once, with its hours, minutes, seconds and picture as they
    /// stand there (TC-24).
    Whole {
        from: u32,
        says: [u8; 4],
        at: Instant,
    },
}

/// A device that takes MIDI and is open. When it is dropped, what it was given last still goes out.
/// At the latest [`NOTICED`] after it is gone it has a problem.
pub trait Synth: Send {
    /// What it is, for a person.
    fn says(&self) -> String;

    /// Gives it a message of three bytes. That does not wait until it is out.
    fn sends(&mut self, bytes: [u8; 3]);

    /// Why it takes none any more, if so.
    fn problem(&mut self) -> Option<String>;
}

/// What a tick gives to an output for sound.
#[derive(Clone, Debug)]
pub struct Played {
    /// How long after the begin of the run the tick lies, and how long it lasts, in units of show time.
    pub at: i128,
    pub lasts: i128,
    /// The voices that sound in it. One that sounded before and is not among them ends (FILE-12).
    pub voices: Vec<Sounding>,
}

/// Samples of an output for sound that follow each other, as an island in the clock of samples gives them (DEVICE-76).
/// Where the next ones do not begin at their end, nobody gives anything between them (DEVICE-64); what is there already
/// for a time that comes again does not count any more.
#[derive(Clone, Debug, PartialEq)]
pub struct Samples {
    /// When the tick of `show` lay with which they come, and when the first of them lies: how long after the begin of the
    /// run, in units of show time.
    pub given: i128,
    pub at: i128,
    /// How many of them last a second.
    pub rate: u32,
    /// How many of them the island computes at once: an output fades out in no more than that where nobody gives anything
    /// any more (DEVICE-64).
    pub block: u32,
    /// `Panic` is on: they go on, and none is heard (CUE-49).
    pub is_silent: bool,
    /// Each for the left and the right, twice the same where it is one number (DEVICE-77), and none where a tick of the
    /// island gives nothing. They may be beyond what a device plays, or not finite (DEVICE-79, DEVICE-98).
    pub samples: Vec<Option<[f32; 2]>>,
}

/// A voice in a tick.
#[derive(Clone, Debug)]
pub struct Sounding {
    /// The same number in each tick in which it goes on.
    pub voice: u64,
    /// The name of the film or the sound.
    pub name: String,
    /// What stands in it; none while that is gone.
    pub of: Option<Arc<Medium>>,
    /// Whether that begins again at its end.
    pub loops: bool,
    pub does: Does,
    /// Where in the file the tick finds it, in units of show time, if it went on from tick to tick without fail.
    pub place: i128,
    /// Which time the program names: a voice that sounds goes on where it is as long as that is near to this one, and
    /// goes there otherwise (FILE-08, FILE-09).
    pub time: i128,
    /// How loud it is from the begin of the tick to its end, in a straight line (FILE-23).
    pub factor: [f32; 2],
    /// Where each `pan` has put it, the inner one first, in the tick before and in this one (STEREO-47, STEREO-51).
    pub places: [Vec<f32>; 2],
}

impl Sounding {
    /// With which factors the left and the right of the file play on the left and on the right, in the tick before and
    /// in this one; between them they change in a straight line (STEREO-48, STEREO-49, STEREO-54, STEREO-62). A file
    /// with one channel has the same on both.
    pub fn sides(&self, is_mono: bool) -> [[[f32; 2]; 2]; 2] {
        self.places
            .each_ref()
            .map(|places| pan::through(is_mono, places))
    }
}

/// What a voice does in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// It is silent and waits at its place (FILE-10).
    Waits,
    /// It goes on (FILE-08).
    Plays,
    /// It goes to its place, which is elsewhere (FILE-09).
    Jumps,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FILE-02, STORE-23: a show has a time once it has begun, for all that have it, and goes on with the one it had.
    #[test]
    fn a_show_has_a_time_once_it_has_begun() {
        let (show, second) = (Show::default(), Duration::from_secs(1));
        let (other, now) = (show.clone(), Instant::now());
        assert_eq!(other.time(now), None);
        show.goes_on(7 * second);
        assert_eq!(other.time(now), None);
        show.begins(now);
        assert_eq!(other.time(now), Some(7 * second));
        assert_eq!(other.time(now + 2 * second), Some(9 * second));
    }
}
