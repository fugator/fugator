//! The files of a program that plays (`87-files`), in the folder of its project (FILE-74): what its sources read, also
//! when it changes, and what a `CsvLog` and a `Folder` write.
//!
//! What was read last of each file is kept in a hidden folder beside them, so that it holds where the file cannot be
//! read when the program begins again (FILE-47). In another one lies what the `Stored` hold (STORE-20), and in a third
//! one what the islands leave that go on over a restart (STORE-24).

pub(crate) mod media;
mod snapshots;
mod stored;
mod watch;
mod writer;

pub(crate) use snapshots::sum;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::command::{State, Told, in_part};
use crate::content::log::Log;
use crate::device::{PATHS, leaves_the_project, plain};
use crate::finite::is_finite;
use crate::kept::File;
use crate::leaf::text_of;
use crate::media::{Media, Opened, Show};
use crate::mode::Mode;
use crate::picture::Picture;
use crate::play::{self, Contents, Incoming, Peripheral, Sent, Snapshot, Unreadable};
use crate::project::Project;
use crate::shown::shown_value;
use crate::together::Together;
use crate::typeface::Face;
use crate::{Size, Value};
use media::{Reader, Shown};
use watch::{Bytes, Look, Place, Reads, Seen, Watch};
use writer::{Content, Files, Lines, When};

/// Where the last content is kept that could be read, from the folder of the project on.
const KEPT: &str = ".fugator/last-read";
/// Where the data folders of the programs lie that a folder holds, each of which has the name of its program (STORE-10).
const STORED: &str = ".fugator/stored";
/// The same for what their islands leave to the next start.
const LEFT: &str = ".fugator/snapshots";
/// Why something is not kept.
const NO_PLACE: &str = "the program lies in no folder where it could be kept";
/// How often at most that is written down of a file that never rests.
const KEEPS: Duration = Duration::from_secs(2);
/// How long the end of a run waits at most until all is written.
const ENDS: Duration = Duration::from_secs(3);

/// Of each source how its file looked, the types as which it was read, and whether it can be.
type Known = HashMap<String, ((Look, String), bool)>;

/// The files of a program that plays.
pub(crate) struct Disk {
    /// The folder of the project; without one no file is read or written.
    folder: Option<PathBuf>,
    /// The name of the program there.
    program: String,
    /// Whether only that is read or written that lies in the folder itself, and nothing to which a link leads.
    is_confined: bool,
    /// Whether anything is written.
    writes: bool,
    mode: Mode,
    /// Whether other computers read the same files, which are to be held against theirs.
    is_together: bool,
    /// Whether all else lies at the one that leads.
    has_only_media: bool,
    /// What reads pictures, films, sounds and fonts, if there is something, and how large the picture of the program
    /// is.
    media: Option<Arc<dyn Media>>,
    size: Size,
    /// The clock of the show.
    pub(crate) show: Show,
    /// Of each source whose file was looked at what was found.
    known: Arc<Mutex<Known>>,
    /// Whether the program plays already, whose ticks nothing may hold up.
    is_playing: bool,
    /// What was read for that and can be of use for the version that is to come.
    opened: Vec<(Peripheral, Look, Opened)>,
    /// The fonts among that.
    faces: HashMap<String, Face>,
    sources: Vec<Source>,
    shown: Vec<Shown>,
    /// What is being read for the version that is to come, and what was.
    loading: Option<Receiver<Vec<Loaded>>>,
    coming: Vec<Loaded>,
    logs: Vec<Written<Lines>>,
    folders: Vec<Written<Folder>>,
    /// Those that the program no longer has, as long as something of what it sent them is still to be written.
    past_logs: Vec<Written<Lines>>,
    past_folders: Vec<Written<Folder>>,
    /// What the folders deliver of the files that nothing even tries to write (FILE-89).
    refused: Vec<Incoming>,
    /// The logs of which it was told that they do not take a record with a number that is not finite.
    unsent: HashSet<String>,
    /// Writes down what was read last.
    keeper: Option<Files>,
    /// Writes down what is stored.
    saves: Option<stored::Keeper>,
    /// Whether it was told that this has no place.
    has_no_place: bool,
    /// What lay there of what the islands left, and what writes it down.
    before: snapshots::Before,
    /// How often it was read: the last was of no use if that is more than once.
    left_read: usize,
    leaves: Option<snapshots::Keeper>,
    /// Whether that has no place, which was told.
    leaves_nothing: bool,
}

/// Where the files of a `Folder` lie, and what writes them.
type Folder = (Place, Files);

/// A `File` of the program.
struct Source {
    of: Peripheral,
    /// The path as the program has it, for a message.
    path: String,
    /// Looks whether the file changes, if the program wants to know that.
    watch: Option<Watch<Vec<u8>>>,
    /// What stood in the file when it could be read last, as long as nothing else stands there.
    holds: Option<Vec<u8>>,
    /// What is kept of it, and since when, if this run has written it down.
    kept: Option<Vec<u8>>,
    kept_at: Option<Instant>,
    /// What was read last while it never rested, and is not kept yet.
    to_keep: Option<Vec<u8>>,
    /// Whether it was told that the file is there and can be read; none as long as nothing was told.
    is_open: Option<bool>,
}

/// A device of the program that writes, by such a writer or, for this reason, not at all.
struct Written<W> {
    of: Peripheral,
    by: Result<W, String>,
    /// Whether it was told that it can write; none as long as nothing was told.
    is_open: Option<bool>,
}

/// A source that is to be read for a version to come.
struct Job {
    of: Peripheral,
    what: ToRead,
}

enum ToRead {
    /// The bytes at this place, and beside them what was read last or, where that is not known, what is kept of it.
    Bytes {
        place: Option<Place>,
        known: Option<Vec<u8>>,
        kept: Option<Place>,
    },
    /// Read so, or for this reason not at all; if it looks as before, this was read already.
    Medium(Result<Reader, String>, Option<Box<(Look, Opened)>>),
}

/// A source as it was read for a version to come.
struct Loaded {
    of: Peripheral,
    what: Read,
}

enum Read {
    Bytes {
        look: Look,
        /// What stands there, or why that cannot be read; none where nothing is there.
        read: Option<Result<Vec<u8>, String>>,
        kept: Option<Vec<u8>>,
    },
    Medium(media::Read),
}

impl Loaded {
    /// What comes in of it; none where nothing is there.
    fn comes_in(&self) -> Option<Incoming> {
        let name = self.of.name.clone();
        match &self.what {
            Read::Bytes { read, kept, .. } => {
                let contents = Contents {
                    bytes: read.clone()?,
                    before: kept.clone(),
                    is_whole: true,
                };
                Some(Incoming::File(name, contents))
            }
            Read::Medium(read) => {
                let (_, _, read) = read.as_ref().ok()?;
                let medium = read.as_ref()?.as_ref().ok();
                let medium = medium.map(|opened| opened.medium.clone());
                Some(Incoming::Medium(name, medium))
            }
        }
    }
}

impl Job {
    fn reads(self) -> Loaded {
        let what = match self.what {
            ToRead::Bytes { place, known, kept } => {
                let look = place.as_ref().and_then(Place::look);
                let read = place
                    .filter(|_| look.is_some())
                    .and_then(|place| place.read());
                Read::Bytes {
                    // One of which only the capital letters differ is another file.
                    look: look.filter(|_| read.is_some()),
                    read,
                    kept: known.or_else(|| std::fs::read(kept?.whole()).ok()),
                }
            }
            ToRead::Medium(reader, opened) => Read::Medium(reader.map(|reader| {
                let look = reader.look();
                let opened = opened.filter(|opened| opened.0 == look);
                let read = opened.map(|opened| Ok(opened.1));
                let read = read.or_else(|| reader.reads());
                (Box::new(reader), look, read)
            })),
        };
        Loaded { of: self.of, what }
    }
}

/// The path behind `:file` or `:folder`, as the program has it.
fn path_of(of: &Peripheral) -> Option<String> {
    let mut paths = PATHS.iter().filter_map(|word| of.options.get(*word));
    text_of(paths.next()?)
}

/// A file whose picture an output falls back to, where it is read anew when it changes (FILE-66).
#[derive(Debug)]
pub(crate) struct Still {
    size: Size,
    watch: Option<Watch<Opened>>,
}

impl Still {
    /// The picture in a file of the project, all of it on a raster of this size (FALLBACK-02); none where it cannot be
    /// shown. That is so also where it lies outside of the project (FILE-74).
    pub(crate) fn of(project: &Project, file: &str, size: Size) -> (Option<Picture>, Still) {
        let mut still = Still { size, watch: None };
        if leaves_the_project(file) {
            return (None, still);
        }
        let of = Peripheral {
            name: file.to_string(),
            kind: "Image",
            options: [(
                ":file".to_string(),
                shown_value(&Value::String(file.to_string())),
            )]
            .into(),
            is_set_up: true,
            fields: Vec::new(),
            has_a_wall_time: false,
            goes_by_the_clock: false,
        };
        let Ok(reader) = Disk::of(project, size, false).reader(&of) else {
            return (None, still);
        };
        let look = reader.look();
        let opened = reader.reads().and_then(Result::ok);
        let picture = opened.and_then(|opened| still.picture(&opened));
        still.watch = is_watched(&of, project.mode()).then(|| Watch::begins(reader, look));
        (picture, still)
    }

    /// Whether its picture may still become another one.
    pub(crate) fn is_watched(&self) -> bool {
        self.watch.is_some()
    }

    /// The picture now, or that it cannot be shown any more, if the file has changed since the last time and rests.
    pub(crate) fn changes(&self) -> Option<Option<Picture>> {
        match self.watch.as_ref()?.sees().last()? {
            Seen::Holds(_, false) => None,
            Seen::Holds(Ok(opened), true) => Some(self.picture(&opened)),
            Seen::Holds(Err(_), true) | Seen::Gone => Some(None),
        }
    }

    fn picture(&self, opened: &Opened) -> Option<Picture> {
        let onto = match self.size {
            Size::Of(width, height) => Some([width, height]),
            Size::Without | Size::Unknown => None,
        };
        opened.medium.still(onto).map(|of| Picture::from(&*of))
    }
}

/// Whether the file or the folder of a source is read anew when it changes.
fn is_watched(of: &Peripheral, mode: Mode) -> bool {
    mode.reads_anew(of.options.get(":watch").map(String::as_str))
}

fn is_now(name: &str, state: State) -> Told {
    let name = name.to_string();
    Told::Device { name, state }
}

impl Disk {
    pub(crate) fn of(project: &Project, size: Size, writes: bool) -> Disk {
        Disk {
            folder: project.folder().map(Path::to_path_buf),
            program: project.program().name.clone(),
            is_confined: project.is_confined(),
            writes,
            mode: project.mode(),
            is_together: project.together().is_some(),
            has_only_media: matches!(project.together(), Some(Together::Follows(_))),
            media: project.media().cloned(),
            size,
            show: Show::default(),
            known: Arc::default(),
            is_playing: false,
            opened: Vec::new(),
            faces: HashMap::new(),
            sources: Vec::new(),
            shown: Vec::new(),
            loading: None,
            coming: Vec::new(),
            logs: Vec::new(),
            folders: Vec::new(),
            past_logs: Vec::new(),
            past_folders: Vec::new(),
            refused: Vec::new(),
            unsent: HashSet::new(),
            keeper: None,
            saves: None,
            has_no_place: false,
            before: snapshots::Before::default(),
            left_read: 0,
            leaves: None,
            leaves_nothing: false,
        }
    }

    /// The same files as they are looked at beside the ticks: whether the sources of the version that comes next can be read.
    /// What it finds out this one knows too.
    pub(crate) fn beside(&self, project: &Project) -> Disk {
        Disk {
            known: Arc::clone(&self.known),
            is_playing: self.is_playing,
            ..Disk::of(project, self.size, false)
        }
    }

    /// Where a file of the program lies, or why it has no place.
    fn place(&self, of: &Peripheral) -> Result<Place, String> {
        let path = path_of(of).ok_or("it names no file")?;
        let folder = self.folder.as_ref();
        let folder = folder.ok_or("the program lies in no folder")?;
        let place = Place {
            folder: folder.clone(),
            path: plain(&path),
            is_confined: self.is_confined,
        };
        match place.is_in_reach() {
            true => Ok(place),
            false => Err(format!("{path} leads out of the folder of the program")),
        }
    }

    /// The font in the file of each source of which [`Disk::can_read`] found that one is there.
    pub(crate) fn faces(&self) -> &HashMap<String, Face> {
        &self.faces
    }

    /// Whether what a source reads is there and can be read as what it is for the program (FILE-72), also where the
    /// program names no file.
    pub(crate) fn can_read(&mut self, source: &play::Source<'_>) -> bool {
        let of = &source.of;
        if media::is_one(of.kind) {
            return self.can_read_medium(of);
        }
        if self.has_only_media {
            return true;
        }
        if !self.has(of) {
            return false;
        }
        let place = match self.place(of) {
            Ok(place) if of.kind == "File" => place,
            _ => return true,
        };
        // A large file is not read again for each version of the program that comes.
        let known = (place.look(), source.types());
        if let Some(can_read) = self.is_known(of, &known) {
            return can_read;
        }
        let Some(Ok(bytes)) = place.read() else {
            return false;
        };
        let can_read = source.takes(&bytes);
        if let Some(can_read) = can_read {
            self.knows(of, known, can_read);
        }
        can_read.unwrap_or(true)
    }

    /// The same of a picture, a film, a sound or a font.
    fn can_read_medium(&mut self, of: &Peripheral) -> bool {
        if !self.has(of) {
            return false;
        }
        let Ok(reader) = self.reader(of) else {
            return true;
        };
        let look = reader.look();
        let known = (look, format!("{of:?}"));
        if let Some(can_read) = self.is_known(of, &known) {
            return can_read;
        }
        if self.is_playing {
            // It takes too long beside the ticks, and will be known when the version is loaded.
            return true;
        }
        let opened = reader.reads().and_then(Result::ok);
        let can_read = opened.is_some();
        self.opened.retain(|opened| opened.0.name != of.name);
        let face = opened.as_ref().and_then(|of| of.medium.face());
        self.faces
            .extend(face.map(|face| (of.name.clone(), face.clone())));
        let opened = opened.filter(|_| !media::is_for_later(of));
        self.opened
            .extend(opened.map(|opened| (of.clone(), look, opened)));
        self.knows(of, known, can_read);
        can_read
    }

    /// Whether the file of a source that looks so and is read as this can be, if that was found out before.
    fn is_known(&self, of: &Peripheral, known: &(Look, String)) -> Option<bool> {
        let all = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let (last, can_read) = all.get(&of.name)?;
        (last == known).then_some(*can_read)
    }

    fn knows(&self, of: &Peripheral, known: (Look, String), can_read: bool) {
        let mut all = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(of.name.clone(), (known, can_read));
    }

    /// Whether what a source reads is there and can be opened, also where the program names no file.
    fn has(&self, of: &Peripheral) -> bool {
        let Some(path) = path_of(of) else { return true };
        let place = self.place(of).ok().filter(Place::is_written_so);
        place.is_some_and(|place| match path.is_empty() {
            true => false,
            false if of.options.contains_key(":folder") => place.whole().read_dir().is_ok(),
            false => place.look().is_some() && std::fs::File::open(place.whole()).is_ok(),
        })
    }

    /// What reads a picture, a film, a sound, a font or a folder of the program, or why nothing does.
    fn reader(&self, of: &Peripheral) -> Result<Reader, String> {
        let place = self.place(of)?;
        let media = self.media.as_ref();
        let media = media.ok_or("this program reads no pictures, films, sounds and fonts")?;
        let reader = Reader::of(of, place, media, (self.size, &self.show, self.mode));
        Ok(match self.is_together {
            true => reader.with_sums(),
            false => reader,
        })
    }

    /// Where a file of the program lies in which it writes.
    fn place_to_write(&self, of: &Peripheral) -> Result<Place, String> {
        match self.writes {
            true => self.place(of),
            false => Err("no program writes a file here".to_string()),
        }
    }

    /// Where the last content of a file is kept.
    fn kept(&self, of: &Peripheral) -> Option<Place> {
        let place = Place {
            folder: self.folder.clone()?,
            path: format!("{KEPT}/{}", name_kept(of)?),
            is_confined: self.is_confined,
        };
        place.is_in_reach().then_some(place)
    }

    /// The folder that belongs to the program in this one.
    fn own(&self, folder: &str) -> Option<Place> {
        // It is called by the way to it from wherever the command was given.
        let program = self.program.rsplit(['/', '\\']).next()?;
        Some(Place {
            folder: self.folder.clone()?,
            path: format!("{folder}/{program}"),
            is_confined: self.is_confined,
        })
    }

    /// The data folder of the program.
    fn stored(&self) -> Option<Place> {
        self.own(STORED)
    }

    /// What lies in it.
    pub(crate) fn what_is_stored(&self) -> Vec<File> {
        let folder = self.stored();
        folder.map_or_else(Vec::new, |folder| stored::reads_all(&folder))
    }

    /// The path of a file in it, from the folder of the project on.
    pub(crate) fn path_of_stored(&self, file: &str) -> String {
        let folder = self.stored().map_or_else(String::new, |of| of.path);
        match file {
            "" => folder,
            file => format!("{folder}/{file}"),
        }
    }

    /// Writes down what is stored from now on.
    pub(crate) fn stores(&mut self, files: Vec<File>) -> Option<Told> {
        if !self.writes {
            return None;
        }
        let place = self.stored().filter(Place::is_in_reach);
        let Some(place) = place else {
            let is_first = !std::mem::replace(&mut self.has_no_place, true);
            return is_first.then(|| is_now(STORED, State::Gone(NO_PLACE.to_string())));
        };
        let saves = self
            .saves
            .get_or_insert_with(|| stored::Keeper::into(place));
        saves.takes(files);
        None
    }

    /// Which files of it cannot be written, or can be again, since the last time.
    fn told_of_stored(&mut self) -> Vec<Told> {
        let changes = self.saves.as_mut().map(stored::Keeper::changes);
        let told = changes.into_iter().flatten().map(|(file, result)| {
            let state = match result {
                Ok(()) => State::Open("it is written again".to_string()),
                Err(reason) => State::Gone(reason),
            };
            is_now(&self.path_of_stored(&file), state)
        });
        told.collect()
    }

    /// What the islands of the program left to its next start, or why that is of no use; then what was set aside once.
    pub(crate) fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        let folder = self.own(LEFT).filter(Place::is_in_reach)?;
        self.left_read += 1;
        match self.left_read {
            1 => {
                let (left, before) = snapshots::reads(&folder);
                self.before = before;
                left
            }
            2 => snapshots::reads_aside(&folder).map(Ok),
            _ => None,
        }
    }

    /// Whether what they leave is written down.
    pub(crate) fn keeps_snapshots(&self) -> bool {
        self.writes && !self.leaves_nothing
    }

    /// This is what they leave from now on, or nothing is any more.
    pub(crate) fn snaps(&mut self, snapshot: Option<Snapshot>) -> Option<Told> {
        let is_there = self.leaves.is_some() || self.before.is_any();
        if snapshot.is_none() && !is_there {
            return None;
        }
        if self.leaves.is_none() {
            let place = self.own(LEFT).filter(Place::is_in_reach);
            let is_of_use = self.left_read < 2;
            let keeper = |place| snapshots::Keeper::into(place, self.before, is_of_use);
            self.leaves = place.map(keeper);
        }
        let Some(leaves) = &mut self.leaves else {
            self.leaves_nothing = true;
            return Some(is_now(LEFT, State::Gone(NO_PLACE.to_string())));
        };
        leaves.takes(snapshot);
        None
    }

    /// This comes behind it.
    pub(crate) fn notes(&mut self, tick: Vec<u8>) {
        if let Some(leaves) = &mut self.leaves {
            leaves.notes(tick);
        }
    }

    /// Waits for a short time until what they leave now is written, the first time for longer.
    pub(crate) fn stands(&mut self, is_the_first_time: bool) {
        if let Some(leaves) = &mut self.leaves {
            leaves.stands(is_the_first_time);
        }
    }

    /// That it cannot be written, or can be again, if that has changed.
    fn told_of_snapshots(&mut self) -> Option<Told> {
        let state = match self.leaves.as_mut()?.changes()? {
            Ok(()) => State::Open("it is written again".to_string()),
            Err(reason) => State::Gone(reason),
        };
        Some(is_now(&self.own(LEFT)?.path, state))
    }

    /// The last content of a file that this run could read: it may still be on its way to where it is kept.
    fn last_read(&self, of: &Peripheral) -> Option<Vec<u8>> {
        let name = name_kept(of);
        let mut sources = self.sources.iter();
        let source = sources.find(|source| name_kept(&source.of) == name)?;
        source.to_keep.as_ref().or(source.kept.as_ref()).cloned()
    }

    /// Begins to read the files of these sources for the version that is to come, or the first one, all at once and
    /// beside the ticks (FILE-40).
    pub(crate) fn loads(&mut self, sources: &[Peripheral]) {
        // Before the show begins, a source that is none of these goes on from what was read before.
        let is_anew = |loaded: &Loaded| sources.iter().any(|of| of.name == loaded.of.name);
        let is_playing = self.is_playing;
        self.coming.retain(|loaded| !is_playing && !is_anew(loaded));
        self.loading = None;
        let now = sources.iter().filter(|of| !media::is_for_later(of));
        let jobs: Vec<Job> = now.filter_map(|of| self.job(of)).collect();
        self.opened.clear();
        if jobs.is_empty() {
            return;
        }
        let (send, loaded) = channel();
        self.loading = Some(loaded);
        std::thread::spawn(move || {
            let loaded = std::thread::scope(|scope| {
                let jobs = jobs.into_iter().map(|job| scope.spawn(|| job.reads()));
                let jobs: Vec<_> = jobs.collect();
                jobs.into_iter().filter_map(|job| job.join().ok()).collect()
            });
            // Who does not ask for it any more has another version.
            let _ = send.send(loaded);
        });
    }

    /// The program reads these sources, in which nothing stands: one that waits for that is loaded now, beside the ticks.
    pub(crate) fn uses(&mut self, sources: &[&str]) {
        for number in 0..self.shown.len() {
            let shown = &self.shown[number];
            if !shown.is_waiting() || !sources.contains(&shown.of.name.as_str()) {
                continue;
            }
            let of = shown.of.clone();
            if let Some(job) = self.job(&of) {
                let (send, loaded) = channel();
                std::thread::spawn(move || {
                    // Another version may have it no more.
                    let _ = send.send(job.reads());
                });
                self.shown[number].is_loading(loaded);
            }
        }
    }

    /// How a source is read; none where it is none.
    fn job(&mut self, of: &Peripheral) -> Option<Job> {
        let what = match of.kind {
            "File" => ToRead::Bytes {
                place: self.place(of).ok(),
                known: self.last_read(of),
                kept: self.kept(of),
            },
            kind if media::is_one(kind) => {
                let opened = self.opened.iter().position(|opened| opened.0 == *of);
                let opened = opened.map(|k| self.opened.swap_remove(k));
                ToRead::Medium(
                    self.reader(of),
                    opened.map(|(_, look, opened)| Box::new((look, opened))),
                )
            }
            _ => return None,
        };
        let of = of.clone();
        Some(Job { of, what })
    }

    /// What was read so; none while that takes.
    pub(crate) fn loaded(&mut self, waits: bool) -> Option<Vec<Incoming>> {
        if let Some(loading) = &self.loading {
            let loaded: Vec<Loaded> = match waits {
                true => loading.recv().unwrap_or_default(),
                false => match loading.try_recv() {
                    Err(TryRecvError::Empty) => return None,
                    loaded => loaded.unwrap_or_default(),
                },
            };
            self.loading = None;
            for Loaded { of, what } in &loaded {
                if let Read::Medium(Ok((_, look, Some(read)))) = what {
                    self.knows(of, (*look, format!("{of:?}")), read.is_ok());
                }
            }
            self.coming.extend(loaded);
        }
        Some(self.coming.iter().filter_map(Loaded::comes_in).collect())
    }

    /// Whether this picture, film, sound or font was read for the version to come and cannot be: that was not known
    /// before.
    pub(crate) fn is_unreadable(&self, of: &Peripheral) -> bool {
        let is_unreadable = |loaded: &Loaded| match &loaded.what {
            Read::Medium(Ok((_, _, read))) => matches!(read, Some(Err(_))),
            _ => false,
        };
        let mut coming = self.coming.iter().filter(|loaded| loaded.of == *of);
        coming.any(is_unreadable)
    }

    /// The version that was to come does not.
    pub(crate) fn stays(&mut self) {
        self.coming.clear();
        self.loading = None;
    }

    /// Opens the files of a program, or of the version that takes the place of another one, and closes those that it
    /// no longer has. Says of each that has changed how it is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        self.is_playing = true;
        let mut told = Vec::new();
        let of_kind = |kind: &str| -> Vec<&Peripheral> {
            let is_one = |of: &&Peripheral| of.kind == kind && of.is_set_up;
            devices.iter().filter(is_one).collect()
        };
        self.opens_sources(&of_kind("File"), &mut told);
        let are_shown = devices
            .iter()
            .filter(|of| media::is_one(of.kind) && of.is_set_up);
        self.opens_media(are_shown, &mut told);
        self.coming.clear();
        self.opens_logs(&of_kind("CsvLog"), &mut told);
        self.opens_folders(&of_kind("Folder"), &mut told);
        told
    }

    fn opens_sources(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.sources);
        for &of in devices {
            let last = before.iter().position(|source| source.of.name == of.name);
            let last = last.map(|last| before.swap_remove(last));
            let loaded = self.has_loaded(&of.name);
            let is_watched = is_watched(of, self.mode);
            let path = path_of(of).unwrap_or_default();
            let place = self.place(of);
            // One that goes on is as it was, but that its file may be watched from now on or no longer.
            if loaded.is_none()
                && let Some(mut last) = last
            {
                let held = last.holds.clone();
                last.watch = match (last.watch, is_watched, &place) {
                    (Some(watch), true, _) => Some(watch),
                    (None, true, Ok(place)) => {
                        let look = place.look();
                        Some(Watch::begins(Bytes(place.clone(), held), look))
                    }
                    _ => None,
                };
                (last.of, last.path) = (of.clone(), path);
                self.sources.push(last);
                continue;
            }
            if let Some(mut last) = last {
                self.keeps_what_waits(&mut last);
            }
            let (look, bytes, kept) = match loaded {
                Some(Loaded {
                    what: Read::Bytes { look, read, kept },
                    ..
                }) => (look, read.and_then(Result::ok), kept),
                _ => (None, None, None),
            };
            let problem = match &place {
                Err(problem) => Some(problem.clone()),
                Ok(_) if look.is_none() => Some(format!("{path} is not there")),
                Ok(_) => None,
            };
            let watch = place.ok().filter(|_| is_watched);
            self.sources.push(Source {
                of: of.clone(),
                path,
                watch: watch.map(|place| Watch::begins(Bytes(place, bytes), look)),
                holds: None,
                kept,
                kept_at: None,
                to_keep: None,
                is_open: problem.is_some().then_some(false),
            });
            told.extend(problem.map(|problem| is_now(&of.name, State::Gone(problem))));
        }
        for mut last in before {
            self.keeps_what_waits(&mut last);
            if devices.iter().all(|of| of.name != last.of.name) {
                told.push(is_now(&last.of.name, State::Closed));
            }
        }
    }

    /// Takes what was read of the source of this name for the version that plays now.
    fn has_loaded(&mut self, name: &str) -> Option<Loaded> {
        let loaded = self.coming.iter().position(|loaded| loaded.of.name == name);
        loaded.map(|loaded| self.coming.swap_remove(loaded))
    }

    fn opens_media<'p>(
        &mut self,
        devices: impl Iterator<Item = &'p Peripheral>,
        told: &mut Vec<Told>,
    ) {
        let mut before = std::mem::take(&mut self.shown);
        for of in devices {
            let last = before.iter().position(|last| last.of.name == of.name);
            let last = last.map(|last| before.swap_remove(last));
            let last = match (self.has_loaded(&of.name), last) {
                (Some(Loaded { of, what }), _) => match what {
                    Read::Medium(read) => Some(Shown::of(&of, read, told)),
                    Read::Bytes { .. } => None,
                },
                (None, last) => last,
            };
            let shown = match last {
                Some(last) if last.of == *of => last,
                Some(mut last) => {
                    last.goes_on(of, self.reader(of));
                    last
                }
                None => Shown::waits(of, self.has(of), told),
            };
            self.shown.push(shown);
        }
        let closed = before
            .iter()
            .map(|last| is_now(&last.of.name, State::Closed));
        told.extend(closed);
    }

    fn opens_logs(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.logs);
        told.extend(closed(&before, devices));
        for &of in devices {
            if let Some(same) = before.iter().position(|last| last.of == *of) {
                self.logs.push(before.swap_remove(same));
                continue;
            }
            // For the program it stays the same device where only the fields of its lines are others, and so it hears
            // of it only what changes.
            let is_same =
                |last: &&Written<Lines>| last.of.name == of.name && last.of.options == of.options;
            let is_open = before.iter().find(is_same).and_then(|last| last.is_open);
            let log = Log::of(of);
            let head = log.head(&of.fields);
            let by = self.place_to_write(of).map(|place| {
                // Lines of another table go on in the same file only behind those of the one before.
                let last = [&mut before, &mut self.past_logs];
                let last = last.into_iter().find_map(|all| that_writes(all, of));
                match last.filter(|lines| lines.goes_on_as(log, head.clone())) {
                    Some(lines) => lines,
                    None => Lines::into(place, log, head),
                }
            });
            self.logs.push(Written {
                of: of.clone(),
                by,
                is_open,
            });
        }
        before.retain(|last| last.by.is_ok());
        let past = before.iter().flat_map(|last| &last.by);
        past.for_each(|lines| lines.ends(false));
        self.past_logs.extend(before);
    }

    fn opens_folders(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.folders);
        told.extend(closed(&before, devices));
        for &of in devices {
            if let Some(same) = before.iter().position(|last| last.of == *of) {
                self.folders.push(before.swap_remove(same));
                continue;
            }
            let by = self.place_to_write(of).map(|place| {
                // A file of a name that is already on its way there is written before this one's.
                let last = [&mut before, &mut self.past_folders];
                let last = last.into_iter().find_map(|all| that_writes(all, of));
                let last = last.filter(|(_, files)| files.goes_on());
                last.unwrap_or_else(|| (place, Files::new()))
            });
            self.folders.push(Written {
                of: of.clone(),
                by,
                is_open: None,
            });
        }
        before.retain(|last| last.by.is_ok());
        let past = before.iter().flat_map(|last| &last.by);
        past.for_each(|(_, files)| files.ends());
        self.past_folders.extend(before);
    }

    /// What has happened to the files since the last tick, and what there is to tell of it.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, mut told) = (Vec::new(), self.told_of_stored());
        told.extend(self.told_of_snapshots());
        let mut to_keep = Vec::new();
        for source in &mut self.sources {
            let name = &source.of.name;
            for seen in source.watch.iter().flat_map(Watch::sees) {
                match seen {
                    Seen::Holds(Ok(bytes), is_whole) if source.holds.as_ref() == Some(&bytes) => {
                        // The program has it already; now it has rested, too.
                        if is_whole {
                            to_keep.push((name.clone(), bytes));
                        }
                    }
                    Seen::Holds(bytes, is_whole) => {
                        let contents = Contents {
                            bytes,
                            before: None,
                            is_whole,
                        };
                        incoming.push(Incoming::File(name.clone(), contents));
                    }
                    Seen::Gone => {
                        source.holds = None;
                        source.is_open = Some(false);
                        incoming.push(Incoming::Gone(name.clone()));
                        let reason = format!("{} is not there", source.path);
                        told.push(is_now(name, State::Gone(reason)));
                    }
                }
            }
        }
        to_keep
            .into_iter()
            .for_each(|(name, bytes)| self.keeps(&name, bytes, true));
        for shown in &mut self.shown {
            if let Some(loaded) = shown.is_loaded() {
                incoming.extend(loaded.comes_in());
                if let Read::Medium(read) = loaded.what {
                    *shown = Shown::of(&loaded.of, read, &mut told).comes_now();
                }
            }
            shown.comes_in(&mut incoming, &mut told);
        }
        for log in &mut self.logs {
            let state = match &log.by {
                Ok(lines) => lines.state(),
                Err(reason) => Some(Err(reason.clone())),
            };
            log.tells(state, &mut incoming, &mut told);
        }
        for folder in &mut self.folders {
            let state = folder.by.as_ref().map(|_| ()).map_err(String::clone);
            folder.tells(Some(state), &mut incoming, &mut told);
        }
        for log in self.logs.iter().chain(&self.past_logs) {
            told.extend(log.lost());
        }
        incoming.append(&mut self.refused);
        for folder in &self.folders {
            for (name, result) in folder.tried() {
                incoming.push(delivered(&folder.of.name, &name, &result));
                told.extend(result.err().map(|reason| folder.misses(name, &reason)));
            }
        }
        for folder in &self.past_folders {
            told.extend(folder.not_written());
        }
        let is_left = |log: &Written<Lines>| log.by.iter().any(|lines| !lines.is_done());
        self.past_logs.retain(is_left);
        self.past_folders.retain(|folder| {
            let is_left = folder.by.iter().any(|(_, files)| !files.is_done());
            told.extend(folder.not_written());
            is_left
        });
        (incoming, told)
    }

    /// The program has taken what stands in the file of a source, or no one can read it.
    pub(crate) fn reads(
        &mut self,
        name: &str,
        contents: &Contents,
        read: Result<(), Unreadable>,
    ) -> Option<Told> {
        let source = self.sources.iter_mut();
        let source = source.into_iter().find(|source| source.of.name == name)?;
        let was_open = source.is_open.replace(read.is_ok()) == Some(true);
        let state = match read {
            Ok(()) => {
                let bytes = contents.bytes.clone().ok();
                source.holds.clone_from(&bytes);
                let state = State::Open(source.path.clone());
                if let Some(bytes) = bytes {
                    self.keeps(name, bytes, contents.is_whole);
                }
                (!was_open).then_some(state)?
            }
            Err(Unreadable { line, reason }) => {
                source.holds = None;
                let line = line.map(|line| format!(", line {line}"));
                let line = line.unwrap_or_default();
                State::Gone(format!("{}{line}: {reason}", source.path))
            }
        };
        Some(is_now(name, state))
    }

    /// Keeps what was read last of a file. Of one that never rests this is not written down each time.
    fn keeps(&mut self, name: &str, bytes: Vec<u8>, is_whole: bool) {
        let mut sources = std::mem::take(&mut self.sources);
        if let Some(source) = sources.iter_mut().find(|source| source.of.name == name) {
            let is_soon = source.kept_at.is_some_and(|at| at.elapsed() < KEEPS);
            source.to_keep = Some(bytes);
            if is_whole || !is_soon {
                self.keeps_what_waits(source);
            }
        }
        self.sources = sources;
    }

    /// Writes down what was read last of a file and is not kept yet.
    fn keeps_what_waits(&mut self, source: &mut Source) {
        let bytes = source.to_keep.take();
        let Some(bytes) = bytes.filter(|bytes| source.kept.as_ref() != Some(bytes)) else {
            return;
        };
        let place = self.kept(&source.of).filter(|_| self.writes);
        let Some((folder, name)) = place.as_ref().and_then(Place::parted) else {
            return;
        };
        source.kept = Some(bytes.clone());
        source.kept_at = Some(Instant::now());
        let keeper = self.keeper.get_or_insert_with(Files::new);
        // Where it cannot be kept, the next start does without it.
        let _ = keeper.takes(&folder, name, Content::Bytes(bytes));
    }

    /// Writes what the program has sent in the run that has begun then.
    pub(crate) fn sends(&mut self, sent: Vec<Sent>, begun: Instant) -> Vec<Told> {
        let mut told = Vec::new();
        for Sent {
            device,
            at,
            wall_clock,
            message,
            ..
        } in sent
        {
            if let Some(log) = self.logs.iter().find(|log| log.of.name == device) {
                // DEVICE-99.
                if !is_finite(&message) {
                    if self.unsent.insert(device) {
                        let reason = "a number in it is not finite";
                        told.push(log.misses(in_part(shown_value(&message)), reason));
                    }
                    continue;
                }
                // The clock on the wall can be set while the show time goes on.
                let ago = begun.elapsed().saturating_sub(at);
                let when = || When::At(SystemTime::now() - ago);
                let when = wall_clock.map_or_else(when, When::Shown);
                if let Ok(lines) = &log.by {
                    lines.takes(when, message);
                }
            } else if let Some(folder) = self.folders.iter().find(|of| of.of.name == device)
                && let Value::ToWrite { name, content } = message
            {
                let taken = match &folder.by {
                    Ok((folder, files)) => files.takes(folder, &name, Content::Value(*content)),
                    Err(reason) => Err(reason.clone()),
                };
                if taken.is_err() {
                    self.refused.push(delivered(&device, &name, &taken));
                }
                // That a folder takes nothing was told once.
                if let (Err(reason), Ok(_)) = (taken, &folder.by) {
                    told.push(folder.misses(name, &reason));
                }
            }
        }
        told
    }

    /// The run is over: waits until all is written, and tells what is not.
    pub(crate) fn ends(&mut self) -> Vec<Told> {
        for mut source in std::mem::take(&mut self.sources) {
            self.keeps_what_waits(&mut source);
        }
        let mut logs = std::mem::take(&mut self.logs);
        logs.append(&mut self.past_logs);
        let mut folders = std::mem::take(&mut self.folders);
        folders.append(&mut self.past_folders);
        let keeper = self.keeper.take();
        self.saves.iter().for_each(stored::Keeper::ends);
        let leaves = self.leaves.take();
        leaves.iter().for_each(snapshots::Keeper::ends);
        let lines = logs.iter().flat_map(|log| &log.by);
        lines.for_each(|lines| lines.ends(true));
        let files = folders.iter().flat_map(|folder| &folder.by);
        files.for_each(|(_, files)| files.ends());
        keeper.iter().for_each(Files::ends);
        let mut told = Vec::new();
        let until = Instant::now() + ENDS;
        let left = || until.saturating_duration_since(Instant::now());
        for log in &logs {
            let count = log.by.as_ref().map_or(0, |lines| lines.left(left()));
            if count > 0 {
                told.push(log.misses(format!("{count} lines"), "the file could not be written"));
            }
        }
        for folder in &folders {
            let Ok((_, files)) = &folder.by else { continue };
            let count = files.left(left());
            told.extend(folder.not_written());
            if count > 0 {
                told.push(folder.misses(format!("{count} files"), "they are not written yet"));
            }
        }
        if let Some(keeper) = keeper {
            keeper.left(left());
        }
        if let Some(saves) = &self.saves {
            let not_written = saves.left(left());
            told.extend(self.told_of_stored());
            told.extend(not_written.into_iter().map(|file| Told::Missed {
                device: self.path_of_stored(&file),
                message: "what was saved last".to_string(),
                reason: "the file could not be written".to_string(),
            }));
        }
        let left = leaves.map_or(Ok(()), |leaves| leaves.left(left()));
        told.extend(left.err().map(|reason| Told::Missed {
            device: self.own(LEFT).map_or_else(String::new, |of| of.path),
            message: "what its islands left last".to_string(),
            reason,
        }));
        told
    }
}

/// The name under which the last content of a file is kept.
fn name_kept(of: &Peripheral) -> Option<String> {
    let path = plain(&path_of(of)?);
    Some(path.replace('%', "%25").replace('/', "%2F"))
}

/// Takes away what writes where this device is to write.
fn that_writes<W>(all: &mut Vec<Written<W>>, of: &Peripheral) -> Option<W> {
    let path = |of: &Peripheral| path_of(of).map(|path| plain(&path));
    let place = path(of);
    let is_it = |last: &Written<W>| last.by.is_ok() && path(&last.of) == place;
    let last = all.iter().position(is_it)?;
    all.swap_remove(last).by.ok()
}

/// Says that these devices are closed, but for those with a name that the program still has.
fn closed<W>(before: &[Written<W>], devices: &[&Peripheral]) -> impl Iterator<Item = Told> {
    let is_left = |last: &&Written<W>| devices.iter().all(|of| of.name != last.of.name);
    let closed = before.iter().filter(is_left);
    closed.map(|last| is_now(&last.of.name, State::Closed))
}

/// What the `Folder` of this name delivers of a file: whether it is written, or why not (FILE-89).
fn delivered(device: &str, name: &str, result: &Result<(), String>) -> Incoming {
    let text = |of: &str| shown_value(&Value::String(of.to_string()));
    let says = match result {
        Ok(()) => format!("(Ok {})", text(name)),
        Err(reason) => format!("(Err (Error :text {} :unfinished false))", text(reason)),
    };
    Incoming::Says(device.to_string(), format!("results {says}"))
}

impl Written<Lines> {
    /// Tells how many lines were lost since the last time.
    fn lost(&self) -> Option<Told> {
        let lost = self.by.as_ref().map_or(0, Lines::lost);
        let reason = "more waited than are held while the file cannot be written";
        (lost > 0).then(|| self.misses(format!("{lost} lines"), reason))
    }
}

impl Written<Folder> {
    /// The names of the files that were tried since the last time, each with what became of it.
    fn tried(&self) -> impl Iterator<Item = (String, Result<(), String>)> {
        self.by.iter().flat_map(|(_, files)| files.written())
    }

    /// Tells which of them could not be written.
    fn not_written(&self) -> impl Iterator<Item = Told> {
        let tried = self.tried();
        tried.filter_map(|(name, result)| Some(self.misses(name, &result.err()?)))
    }
}

impl<W> Written<W> {
    /// Nothing comes of what the program has sent, for this reason.
    fn misses(&self, message: String, reason: &str) -> Told {
        Told::Missed {
            device: self.of.name.clone(),
            message,
            reason: reason.to_string(),
        }
    }

    /// Tells that it can write, or why it cannot, if that is new: the program hears of it as of every device.
    fn tells(
        &mut self,
        state: Option<Result<(), String>>,
        incoming: &mut Vec<Incoming>,
        told: &mut Vec<Told>,
    ) {
        let Some(state) = state else { return };
        let was_open = self.is_open.replace(state.is_ok());
        if was_open == Some(state.is_ok()) {
            return;
        }
        let name = &self.of.name;
        told.push(is_now(
            name,
            match state {
                Ok(()) => {
                    // In the beginning it is there.
                    incoming.extend(was_open.map(|_| Incoming::Back(name.clone())));
                    State::Open(path_of(&self.of).unwrap_or_default())
                }
                Err(reason) => {
                    incoming.push(Incoming::Gone(name.clone()));
                    State::Gone(reason)
                }
            },
        ));
    }
}

impl Log {
    /// How the file of this `CsvLog` is written.
    fn of(of: &Peripheral) -> Log {
        let separator = of.options.get(":separator");
        let time = of.options.get(":time");
        Log {
            separator: match separator.map(String::as_str) {
                Some("\";\"") => ';',
                _ => ',',
            },
            has_time: !of.has_a_wall_time && time.is_none_or(|word| word != "false"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::media::{
        Camera, Input, Instruments, Media, Microphone, Opening, Output, Sight, Speaker, Synth,
    };
    use crate::medium::{Inside, Medium};
    use crate::named::Named;

    /// Films in which nothing stands, and how often one was opened.
    #[derive(Debug, Default)]
    struct Films(AtomicUsize);

    impl Media for Films {
        fn about(&self) -> &'static str {
            "films in which nothing stands"
        }

        fn opens(&self, _: &Opening<'_>) -> Result<Opened, String> {
            self.0.fetch_add(1, Ordering::Relaxed);
            let medium = Medium::film([4, 2], [25, 1], 10, Arc::new(Nothing));
            let medium = medium.ok_or("it has no picture")?;
            let unreadable = Vec::new();
            Ok(Opened { medium, unreadable })
        }

        fn speaks(&self, _: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
            Err(NONE.to_string())
        }

        fn listens(&self, _: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
            Err(NONE.to_string())
        }

        fn looks(&self, _: &Sight<'_>) -> Result<Box<dyn Camera>, String> {
            Err(NONE.to_string())
        }

        fn is_played_on(&self, _: Option<&Named>) -> Result<Box<dyn Instruments>, String> {
            Err(NONE.to_string())
        }

        fn plays_on(&self, _: &Named) -> Result<Box<dyn Synth>, String> {
            Err(NONE.to_string())
        }
    }

    const NONE: &str = "there is none here";

    #[derive(Debug)]
    struct Nothing;

    impl Inside for Nothing {}

    /// STORE-29, FILE-40, FILE-43: before the show begins, a source is read for the version that has broken off, and goes on so in
    /// the program, also where that loops the film now or looks whether the file changes. One that names another file is read anew.
    #[test]
    fn what_goes_on_is_read_once() {
        let folder = std::env::temp_dir().join(format!("fugator-{}-once", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let stands = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
        stands("a.json", "1");
        stands("b.json", "2");
        stands("a.film", "");
        let films = Arc::new(Films::default());
        let program = crate::project::File {
            name: "a.fuga".to_string(),
            text: String::new(),
        };
        let project = Project::new(program, Vec::new())
            .unwrap()
            .in_folder(&folder);
        let project = project.with_media(Some(Arc::clone(&films) as Arc<dyn Media>));
        let of = |name: &str, kind: &'static str, options: &[(&str, &str)]| Peripheral {
            name: name.to_string(),
            kind,
            options: (options.iter())
                .map(|(option, word)| (option.to_string(), word.to_string()))
                .collect(),
            is_set_up: true,
            fields: Vec::new(),
            has_a_wall_time: false,
            goes_by_the_clock: false,
        };
        let anew = of("f", "File", &[(":file", "\"b.json\"")]);
        let before = [
            of("f", "File", &[(":file", "\"a.json\"")]),
            of("g", "File", &[(":file", "\"a.json\"")]),
            of("k", "Video", &[(":file", "\"a.film\"")]),
        ];
        let now = [
            anew.clone(),
            of("g", "File", &[(":file", "\"a.json\""), (":watch", "true")]),
            of("k", "Video", &[(":file", "\"a.film\""), (":loop", "true")]),
        ];
        let mut disk = Disk::of(&project, Size::Of(4, 2), true);
        let read = |disk: &mut Disk, sources: &[Peripheral]| {
            disk.loads(sources);
            let mut read: Vec<_> = (disk.loaded(true).unwrap().into_iter())
                .map(|of| match of {
                    Incoming::File(name, contents) => (name, contents.bytes.unwrap()),
                    Incoming::Medium(name, medium) => (name, vec![medium.is_some().into()]),
                    of => panic!("{of:?}"),
                })
                .collect();
            read.sort();
            read
        };
        let is = |f: &[u8], g: &[u8]| {
            [("f", f), ("g", g), ("k", &[1])]
                .map(|(name, bytes)| (name.to_string(), bytes.to_vec()))
        };
        assert_eq!(read(&mut disk, &before), is(b"1", b"1"));
        // It changes before the program is there.
        stands("a.json", "31");
        assert_eq!(read(&mut disk, &[anew]), is(b"2", b"1"));
        disk.opens(&now);
        assert_eq!(films.0.load(Ordering::Relaxed), 1);
        assert_eq!(disk.shown[0].of, now[2]);
        let change = loop {
            if let Some(change) = disk.comes_in().0.pop() {
                break change;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        let Incoming::File(name, contents) = change else {
            panic!("{change:?}");
        };
        assert_eq!((&*name, contents.bytes), ("g", Ok(b"31".to_vec())));
        // While it plays, only what is read for the next version comes with it.
        let read = read(&mut disk, &before[..1]);
        assert_eq!(read, [("f".to_string(), b"31".to_vec())]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    fn shown(name: &str, kind: &'static str, options: &[(&str, &str)]) -> Peripheral {
        Peripheral {
            name: name.to_string(),
            kind,
            options: (options.iter())
                .map(|(option, word)| (option.to_string(), word.to_string()))
                .collect(),
            is_set_up: true,
            fields: Vec::new(),
            has_a_wall_time: false,
            goes_by_the_clock: false,
        }
    }

    /// SWAP-14: nothing comes any more of what was read for a version that stays out.
    #[test]
    fn a_version_that_stays_out_brings_no_file() {
        let folder = std::env::temp_dir().join(format!("fugator-{}-out", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("a.json"), "1").unwrap();
        let program = crate::project::File {
            name: "a.fuga".to_string(),
            text: String::new(),
        };
        let project = Project::new(program, Vec::new()).unwrap();
        let mut disk = Disk::of(&project.in_folder(&folder), Size::Unknown, false);
        let source = [shown("f", "File", &[(":file", "\"a.json\"")])];
        for has_come in [true, false] {
            disk.loads(&source);
            if has_come {
                assert_eq!(disk.loaded(true).unwrap().len(), 1);
            }
            disk.stays();
            assert!(disk.coming.is_empty() && disk.loaded(true).unwrap().is_empty());
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// FILE-63: a picture, a film or a folder is looked at often enough to see when it rests, and not without a pause between
    /// two looks. What could not be read before is something new only once it can be read.
    #[test]
    fn a_source_is_looked_at_with_pauses() {
        let media: Arc<dyn Media> = Arc::new(Films::default());
        for (kind, option) in [
            ("Image", ":file"),
            ("Images", ":folder"),
            ("Video", ":file"),
        ] {
            let of = shown("k", kind, &[(option, "\"a\"")]);
            let place = Place {
                folder: PathBuf::new(),
                path: "a".to_string(),
                is_confined: false,
            };
            let known = (Size::Unknown, &Show::default(), Mode::Develop);
            let mut reader = Reader::of(&of, place, &media, known);
            let every = reader.every();
            assert!(!every.is_zero() && 2 * every < Duration::from_millis(500));
            let opened = Opened {
                medium: Medium::film([4, 2], [25, 1], 10, Arc::new(Nothing)).unwrap(),
                unreadable: Vec::new(),
            };
            for (read, is_as_before) in [
                (Some(&opened), true),
                (None, false),
                (None, true),
                (Some(&opened), false),
                (Some(&opened), true),
            ] {
                assert_eq!(reader.is_as_before(read), is_as_before, "{kind}");
                // It is tried again only as long as it cannot be read, and not at once.
                let again = |is_read| reader.again(is_read);
                assert_eq!(again(None), again(Some(read.is_some())), "{kind}");
                assert_eq!(again(Some(true)), None, "{kind}");
                assert!(again(Some(false)).is_some_and(|after| after >= every));
            }
        }
    }
}
