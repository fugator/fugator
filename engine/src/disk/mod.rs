//! The files of a program that plays (`87-files`), in the folder of its project (FILE-74): what a `File` reads, also
//! when it changes, and what a `CsvLog` and a `Folder` write.
//!
//! What was read last of each file is kept in a hidden folder beside them, so that it holds where the file cannot be
//! read when the program begins again (FILE-47).

mod watch;
mod writer;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::Value;
use crate::command::{State, Told};
use crate::compute::string_of;
use crate::content::log::Log;
use crate::device::{PATHS, plain};
use crate::play::{self, Contents, Incoming, Peripheral, Sent, Unreadable};
use crate::project::Project;
use watch::{Look, Place, Seen, Watch};
use writer::{Content, Files, Lines};

/// Where the last content is kept that could be read, from the folder of the project on.
const KEPT: &str = ".fugator/last-read";
/// How often at most that is written down of a file that never rests.
const KEEPS: Duration = Duration::from_secs(2);
/// How long the end of a run waits at most until all is written.
const ENDS: Duration = Duration::from_secs(3);

/// The files of a program that plays.
pub(crate) struct Disk {
    /// The folder of the project; without one no file is read or written.
    folder: Option<PathBuf>,
    /// Whether only that is read or written that lies in the folder itself, and nothing to which a link leads.
    is_confined: bool,
    /// Whether anything is written.
    writes: bool,
    /// Of each source whose file was looked at how it looked, the types as which it was read, and whether it can be.
    known: HashMap<String, ((Look, String), bool)>,
    sources: Vec<Source>,
    /// What was read for the version that is to come.
    coming: Vec<Loaded>,
    logs: Vec<Written<Lines>>,
    folders: Vec<Written<Folder>>,
    /// Those that the program no longer has, as long as something of what it sent them is still to be written.
    past_logs: Vec<Written<Lines>>,
    past_folders: Vec<Written<Folder>>,
    /// Writes down what was read last.
    keeper: Option<Files>,
}

/// Where the files of a `Folder` lie, and what writes them.
type Folder = (Place, Files);

/// A `File` of the program.
struct Source {
    of: Peripheral,
    /// The path as the program has it, for a message.
    path: String,
    /// Looks whether the file changes, if the program wants to know that.
    watch: Option<Watch>,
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

/// A file as it was read for a version to come.
struct Loaded {
    of: Peripheral,
    look: Look,
    bytes: Option<Vec<u8>>,
    kept: Option<Vec<u8>>,
}

/// The path behind `:file` or `:folder`, as the program has it.
fn path_of(of: &Peripheral) -> Option<String> {
    let mut paths = PATHS.iter().filter_map(|word| of.options.get(*word));
    paths.next().map(|text| string_of(text))
}

fn is_now(name: &str, state: State) -> Told {
    let name = name.to_string();
    Told::Device { name, state }
}

impl Disk {
    pub(crate) fn of(project: &Project, writes: bool) -> Disk {
        Disk {
            folder: project.folder().map(Path::to_path_buf),
            is_confined: project.is_confined(),
            writes,
            known: HashMap::new(),
            sources: Vec::new(),
            coming: Vec::new(),
            logs: Vec::new(),
            folders: Vec::new(),
            past_logs: Vec::new(),
            past_folders: Vec::new(),
            keeper: None,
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
        };
        match self.reaches(&place) {
            true => Ok(place),
            false => Err(format!("{path} leads out of the folder of the program")),
        }
    }

    /// Whether the program may read and write what lies there.
    fn reaches(&self, place: &Place) -> bool {
        !self.is_confined || place.lies_there()
    }

    /// Whether what a source reads is there and can be read as what it is for the program (FILE-72), also where the
    /// program names no file.
    pub(crate) fn can_read(&mut self, source: &play::Source<'_>) -> bool {
        let of = &source.of;
        if !self.has(of) || of.kind != "File" {
            return self.has(of);
        }
        let Ok(place) = self.place(of) else {
            return true;
        };
        // A large file is not read again for each version of the program that comes.
        let known = (place.look(), source.types());
        if let Some((last, can_read)) = self.known.get(&of.name)
            && *last == known
        {
            return *can_read;
        }
        let Some(Ok(bytes)) = place.read() else {
            return false;
        };
        let can_read = source.takes(&bytes);
        if let Some(can_read) = can_read {
            self.known.insert(of.name.clone(), (known, can_read));
        }
        can_read.unwrap_or(true)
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
        };
        self.reaches(&place).then_some(place)
    }

    /// The last content of a file that could be read.
    fn last_read(&self, of: &Peripheral) -> Option<Vec<u8>> {
        // What this run has read is on its way there.
        let name = name_kept(of);
        let mut sources = self.sources.iter();
        let source = sources.find(|source| name_kept(&source.of) == name);
        let known = source.and_then(|source| source.to_keep.as_ref().or(source.kept.as_ref()));
        known
            .cloned()
            .or_else(|| std::fs::read(self.kept(of)?.whole()).ok())
    }

    /// Reads the files of these sources for the version that is to come, or the first one.
    pub(crate) fn loads(&mut self, sources: &[Peripheral]) -> Vec<Incoming> {
        self.coming.clear();
        let mut incoming = Vec::new();
        for of in sources.iter().filter(|of| of.kind == "File") {
            let place = self.place(of).ok();
            let look = place.as_ref().and_then(Place::look);
            let read = place
                .filter(|_| look.is_some())
                .and_then(|place| place.read());
            let kept = self.last_read(of);
            let bytes = read.as_ref().and_then(|read| read.as_ref().ok()).cloned();
            // One of which only the capital letters differ is another file.
            let look = look.filter(|_| read.is_some());
            incoming.extend(read.map(|bytes| {
                let contents = Contents {
                    bytes,
                    before: kept.clone(),
                    is_whole: true,
                };
                Incoming::File(of.name.clone(), contents)
            }));
            self.coming.push(Loaded {
                of: of.clone(),
                look,
                bytes,
                kept,
            });
        }
        incoming
    }

    /// Opens the files of a program, or of the version that takes the place of another one, and closes those that it
    /// no longer has. Says of each that has changed how it is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        let mut told = Vec::new();
        let of_kind = |kind: &str| -> Vec<&Peripheral> {
            let is_one = |of: &&Peripheral| of.kind == kind && of.is_set_up;
            devices.iter().filter(is_one).collect()
        };
        self.opens_sources(&of_kind("File"), &mut told);
        self.opens_logs(&of_kind("CsvLog"), &mut told);
        self.opens_folders(&of_kind("Folder"), &mut told);
        told
    }

    fn opens_sources(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.sources);
        let mut coming = std::mem::take(&mut self.coming);
        for &of in devices {
            let last = before.iter().position(|source| source.of.name == of.name);
            let last = last.map(|last| before.swap_remove(last));
            let loaded = coming.iter().position(|loaded| loaded.of.name == of.name);
            let loaded = loaded.map(|loaded| coming.swap_remove(loaded));
            let is_watched = of.options.get(":watch").is_none_or(|word| word != "false");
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
                        Some(Watch::begins(place.clone(), place.look(), held))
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
                Some(of) => (of.look, of.bytes, of.kept),
                None => (None, None, None),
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
                watch: watch.map(|place| Watch::begins(place, look, bytes)),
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
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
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
        for folder in self.folders.iter().chain(&self.past_folders) {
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
            message,
        } in sent
        {
            if let Some(log) = self.logs.iter().find(|log| log.of.name == device) {
                // The clock on the wall can be set while the show time goes on.
                let ago = begun.elapsed().saturating_sub(at);
                let moment = SystemTime::now() - ago;
                log.by
                    .iter()
                    .for_each(|lines| lines.takes(moment, message.clone()));
            } else if let Some(folder) = self.folders.iter().find(|of| of.of.name == device)
                && let Ok((folder, files)) = &folder.by
                && let Value::ToWrite { name, content } = message
                && let Err(reason) = files.takes(folder, &name, Content::Value(*content))
            {
                told.push(Told::Missed {
                    device,
                    message: name,
                    reason,
                });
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

impl Written<Lines> {
    /// Tells how many lines were lost since the last time.
    fn lost(&self) -> Option<Told> {
        let lost = self.by.as_ref().map_or(0, Lines::lost);
        let reason = "more waited than are held while the file cannot be written";
        (lost > 0).then(|| self.misses(format!("{lost} lines"), reason))
    }
}

impl Written<Folder> {
    /// Tells which files could not be written, of those that were tried since the last time.
    fn not_written(&self) -> impl Iterator<Item = Told> {
        let tried = self.by.iter().flat_map(|(_, files)| files.written());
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
            has_time: time.is_none_or(|word| word != "false"),
        }
    }
}
