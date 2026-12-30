//! The pictures, films, sounds and fonts of a program that plays, and its folders of pictures: read by whoever can
//! ([`Media`]), and read anew when they change.

use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind, Read as _, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::Duration;

use super::watch::{Look, Place, Reads, Seen, Watch};
use super::{Loaded, is_now, is_watched, path_of};
use crate::Size;
use crate::command::{State, Told};
use crate::media::{Lies, Media, Opened, Opening, Show};
use crate::medium::{Fit, Medium, in_order, is_a_picture};
use crate::mode::Mode;
use crate::play::{Incoming, Peripheral};

/// How long it is between two looks at a folder: each looks at every file in it.
const LOOK_AT_ALL: Duration = Duration::from_millis(100);
/// After how long a file that could not be read is tried again, though it looks the same.
const AGAIN: Duration = Duration::from_secs(10);

/// How many bytes of a file tell it from another one, and in how many pieces.
const PIECE: u64 = 1 << 16;
const PIECES: u64 = 16;

/// Whether a source is loaded only when the program reads it, or before the cue that needs it (FILE-40). No rule says yet
/// what a cue is that needs one, so that is the same.
pub(super) fn is_for_later(of: &Peripheral) -> bool {
    let word = of.options.get(":preload").map(String::as_str);
    matches!(word, Some(":on-use" | ":on-cue"))
}

/// Whether a source of this kind is read by [`Media`].
pub(crate) fn is_one(kind: &str) -> bool {
    matches!(
        kind,
        "Image" | "Images" | "Video" | "Sound" | "Font" | "Model"
    )
}

/// Takes the length of a file and so many pieces of it: the first, the last and others between them at the same distance.
fn pieces(mut file: File, many: u64, sum: &mut DefaultHasher) -> io::Result<()> {
    let length = file.metadata()?.len();
    length.hash(sum);
    let last = length.saturating_sub(PIECE);
    let mut piece = Vec::new();
    for k in 0..many {
        let at = (u128::from(last) * u128::from(k) / u128::from(many - 1)) as u64;
        file.seek(SeekFrom::Start(at))?;
        piece.clear();
        (&mut file).take(PIECE).read_to_end(&mut piece)?;
        piece.hash(sum);
        if length <= PIECE {
            break;
        }
    }
    Ok(())
}

impl Lies for Place {
    fn opens(&self, name: Option<&str>) -> io::Result<File> {
        let place = match name {
            Some(name) => &self.beside(format!("{}/{name}", self.path)),
            None => self,
        };
        match place.is_in_reach() {
            true => File::open(place.whole()),
            false => Err(io::Error::new(ErrorKind::NotFound, "it is not there")),
        }
    }

    fn beside(&self, name: &str) -> io::Result<File> {
        let folder = self
            .path
            .rfind(['/', '\\'])
            .map_or("", |at| &self.path[..=at]);
        Place::beside(self, format!("{folder}{name}")).opens(None)
    }
}

/// Reads a source as the program declares it.
#[derive(Clone, Debug)]
pub(super) struct Reader {
    media: Arc<dyn Media>,
    place: Place,
    kind: &'static str,
    size: Option<[u32; 2]>,
    fit: Fit,
    loops: bool,
    /// The name of the source.
    source: String,
    /// The clock of the show, and whether a film goes by it, as the version of the program that plays reads it.
    show: Show,
    goes_by_it: Arc<AtomicBool>,
    /// Whether it could be read the last time.
    was_read: bool,
    /// Whether the program has it already, and this is about the next content.
    is_again: bool,
    /// Whether it is read anew when it changes.
    is_watched: bool,
    /// Whether it says what tells the bytes of its files from others.
    sums: bool,
}

impl Reader {
    pub(super) fn of(
        of: &Peripheral,
        place: Place,
        media: &Arc<dyn Media>,
        (size, show, mode): (Size, &Show, Mode),
    ) -> Reader {
        let word = |name: &str| of.options.get(name).map(String::as_str);
        Reader {
            media: Arc::clone(media),
            place,
            kind: of.kind,
            size: match size {
                Size::Of(width, height) if word(":size") != Some(":original") => {
                    Some([width, height])
                }
                _ => None,
            },
            fit: word(":fit").and_then(Fit::of).unwrap_or_default(),
            loops: word(":loop") == Some("true"),
            source: of.name.clone(),
            show: show.clone(),
            goes_by_it: Arc::new(AtomicBool::new(of.goes_by_the_clock)),
            was_read: true,
            is_again: false,
            is_watched: is_watched(of, mode),
            sums: false,
        }
    }

    pub(super) fn with_sums(self) -> Reader {
        Reader { sums: true, ..self }
    }

    /// A number for the bytes of these files, or of the one that it reads. A film is too long to read all of it: with the
    /// length and pieces from everywhere in it another file is as good as sure to have another number.
    fn sum(&self, files: &[String]) -> Option<u64> {
        let mut sum = DefaultHasher::new();
        match self.kind {
            "Images" => {
                for name in files {
                    pieces(self.place.opens(Some(name)).ok()?, 2, &mut sum).ok()?;
                }
            }
            _ => pieces(self.place.opens(None).ok()?, PIECES, &mut sum).ok()?,
        }
        Some(sum.finish())
    }

    /// The files of a folder that count, under the names that they have there.
    fn files(&self) -> Option<Vec<String>> {
        if self.kind != "Images" {
            return Some(Vec::new());
        }
        Some(in_order(self.place.files(is_a_picture)?))
    }
}

impl Reads for Reader {
    type Of = Opened;

    fn look(&self) -> Look {
        match self.kind {
            "Images" => self.place.look_at_all(is_a_picture),
            _ => self.place.look(),
        }
    }

    fn reads(&self) -> Option<Result<Opened, String>> {
        self.look()?;
        self.place.is_no_other().ok()?;
        let files = self.files()?;
        let path = self.place.whole();
        let lies: Arc<dyn Lies> = Arc::new(self.place.clone());
        let is_by_the_clock = self.kind == "Video" && self.goes_by_it.load(Ordering::Relaxed);
        let opening = Opening {
            kind: self.kind,
            source: &self.source,
            path: &path,
            lies: &lies,
            files: &files,
            size: self.size,
            fit: self.fit,
            loops: self.loops,
            show: is_by_the_clock.then_some(&self.show),
            is_again: self.is_again,
        };
        let sum = self.sums.then(|| self.sum(&files)).flatten();
        // What decodes a file comes from outside, and a broken file may find a fault in it.
        let read = catch_unwind(AssertUnwindSafe(|| self.media.opens(&opening)));
        let read = read.unwrap_or_else(|_| Err("what reads it broke off".to_string()));
        Some(
            read.and_then(|opened| match opened.medium.kind() == self.kind {
                true => Ok(Opened {
                    medium: opened.medium.with_sum(sum),
                    ..opened
                }),
                false => Err(format!("it is no {}", self.kind)),
            }),
        )
    }

    fn every(&self) -> Duration {
        match self.kind {
            "Images" => LOOK_AT_ALL,
            _ => Duration::from_millis(20),
        }
    }

    fn again(&self, is_read: Option<bool>) -> Option<Duration> {
        (!is_read.unwrap_or(self.was_read)).then_some(AGAIN)
    }

    fn is_as_before(&mut self, of: Option<&Opened>) -> bool {
        std::mem::replace(&mut self.was_read, of.is_some()) == of.is_some()
    }
}

/// Such a source of the program.
pub(super) struct Shown {
    pub(super) of: Peripheral,
    /// The path as the program has it, for a message.
    path: String,
    watch: Option<Watch<Opened>>,
    /// What the reader of the watch knows of the version that plays.
    goes_by_the_clock: Arc<AtomicBool>,
    /// What stands in it, as long as it is there.
    medium: Option<Medium>,
    /// Whether that came in this tick, so that none reads it before the next one (FILE-65).
    is_new: bool,
    /// Whether it was told that it is there and can be read, and what was told of it then.
    is_open: bool,
    said: String,
    /// It is loaded when the program reads it.
    waits: bool,
    /// Where it comes from then.
    loading: Option<Receiver<Loaded>>,
    /// The files of a folder that no one can read, each with the reason, as it was told last.
    missed: Vec<(String, String)>,
}

/// What was read of such a source, and how it looked then; or why there is nothing to read it.
pub(super) type Read = Result<(Box<Reader>, Look, Option<Result<Opened, String>>), String>;

impl Shown {
    pub(super) fn of(of: &Peripheral, read: Read, told: &mut Vec<Told>) -> Shown {
        let mut shown = Shown {
            of: of.clone(),
            path: path_of(of).unwrap_or_default(),
            watch: None,
            goes_by_the_clock: Arc::default(),
            medium: None,
            is_new: false,
            is_open: false,
            said: String::new(),
            waits: false,
            loading: None,
            missed: Vec::new(),
        };
        let state = match read {
            Err(reason) => State::Gone(reason),
            Ok((mut reader, look, read)) => {
                reader.was_read = !matches!(read, Some(Err(_)));
                if reader.is_watched {
                    shown.watches(*reader, look);
                }
                match read {
                    None => State::Gone(shown.is_not_there()),
                    Some(Err(reason)) => State::Gone(shown.unreadable(&reason)),
                    Some(Ok(opened)) => {
                        shown.takes(opened, told);
                        shown.state()
                    }
                }
            }
        };
        shown.tells(state, told);
        shown
    }

    /// The program reads it only behind the tick that begins now.
    pub(super) fn comes_now(self) -> Shown {
        Shown {
            is_new: true,
            ..self
        }
    }

    /// Tells how it is now, but only once.
    fn tells(&mut self, state: State, told: &mut Vec<Told>) {
        let is_same = match &state {
            State::Open(says) => self.is_open && *says == self.said,
            _ => false,
        };
        self.is_open = matches!(state, State::Open(_));
        if let State::Open(says) = &state {
            self.said.clone_from(says);
        }
        if !is_same {
            told.push(is_now(&self.of.name, state));
        }
    }

    /// One that is loaded when the program reads it.
    pub(super) fn waits(of: &Peripheral, is_there: bool, told: &mut Vec<Told>) -> Shown {
        let shown = Shown {
            of: of.clone(),
            path: path_of(of).unwrap_or_default(),
            watch: None,
            goes_by_the_clock: Arc::default(),
            medium: None,
            is_new: false,
            is_open: is_there,
            said: String::new(),
            waits: true,
            loading: None,
            missed: Vec::new(),
        };
        let state = match is_there {
            true => State::Open(format!("{}, waits until the program reads it", shown.path)),
            false => State::Gone(shown.is_not_there()),
        };
        told.push(is_now(&of.name, state));
        shown
    }

    /// Whether it is time to load it once the program reads it.
    pub(super) fn is_waiting(&self) -> bool {
        self.waits && self.loading.is_none()
    }

    pub(super) fn is_loading(&mut self, loaded: Receiver<Loaded>) {
        self.loading = Some(loaded);
    }

    /// What was loaded, once.
    pub(super) fn is_loaded(&mut self) -> Option<Loaded> {
        let loaded = self.loading.as_ref()?.try_recv().ok()?;
        (self.waits, self.loading) = (false, None);
        Some(loaded)
    }

    /// Goes on in another version of the program, which may read it otherwise from now on.
    pub(super) fn goes_on(&mut self, of: &Peripheral, reader: Result<Reader, String>) {
        if self.waits && self.of.options != of.options {
            self.loading = None;
        } else if self.of.options != of.options {
            self.of = of.clone();
            self.path = path_of(of).unwrap_or_default();
            self.watch = None;
            if let Some(mut reader) = reader.ok().filter(|reader| reader.is_watched) {
                reader.was_read = self.is_open;
                let look = reader.look();
                self.watches(reader, look);
            }
        }
        self.goes_by_the_clock
            .store(of.goes_by_the_clock, Ordering::Relaxed);
        self.of = of.clone();
    }

    fn watches(&mut self, mut reader: Reader, look: Look) {
        reader.is_again = true;
        self.goes_by_the_clock = Arc::clone(&reader.goes_by_it);
        self.watch = Some(Watch::begins(reader, look));
    }

    fn state(&self) -> State {
        let says = self.medium.as_ref().map(Medium::says).unwrap_or_default();
        State::Open(format!("{}, {says}", self.path))
    }

    fn is_not_there(&self) -> String {
        format!("{} is not there", self.path)
    }

    fn unreadable(&self, reason: &str) -> String {
        format!("{}: {reason}", self.path)
    }

    /// Holds what was read, and tells which files of a folder could not be (FILE-32).
    fn takes(&mut self, opened: Opened, told: &mut Vec<Told>) {
        // One that no one could read before is told once.
        let is_new = |of: &&(String, String)| !self.missed.contains(of);
        let missed = opened.unreadable.iter().filter(is_new);
        told.extend(missed.map(|(file, reason)| Told::Missed {
            device: self.of.name.clone(),
            message: file.clone(),
            reason: reason.clone(),
        }));
        self.missed = opened.unreadable;
        self.medium = Some(opened.medium);
    }

    /// What has happened to it since the last tick, and what there is to tell of it.
    pub(super) fn comes_in(&mut self, incoming: &mut Vec<Incoming>, told: &mut Vec<Told>) {
        let name = self.of.name.clone();
        let all: Vec<Seen<Opened>> = self.watch.iter().flat_map(Watch::sees).collect();
        for seen in all {
            let state = match seen {
                Seen::Holds(Ok(opened), _) => {
                    self.takes(opened, told);
                    self.is_new = true;
                    incoming.push(Incoming::Medium(name.clone(), self.medium.clone()));
                    self.state()
                }
                // Someone is still writing it.
                Seen::Holds(Err(_), false) => continue,
                Seen::Holds(Err(reason), true) => {
                    incoming.push(Incoming::Medium(name.clone(), None));
                    State::Gone(self.unreadable(&reason))
                }
                Seen::Gone => {
                    self.medium = None;
                    incoming.push(Incoming::Gone(name.clone()));
                    State::Gone(self.is_not_there())
                }
            };
            self.tells(state, told);
        }
        let is_new = std::mem::take(&mut self.is_new);
        let Some(medium) = &self.medium else { return };
        let Some(inside) = medium.inside() else {
            return;
        };
        if !is_new {
            inside.ticks();
        }
        // What only turns out when a picture is unpacked.
        let unreadable = inside.unreadable();
        if unreadable.is_empty() {
            return;
        }
        for (number, reason) in &unreadable {
            let file = medium.named(*number);
            self.missed.push((file.clone(), reason.clone()));
            told.push(Told::Missed {
                device: name.clone(),
                message: file,
                reason: reason.clone(),
            });
        }
        if self.of.kind == "Images" {
            let numbers: Vec<usize> = unreadable.iter().map(|of| of.0).collect();
            self.medium = Some(medium.without(&numbers));
            incoming.push(Incoming::Medium(name, self.medium.clone()));
        }
    }
}
