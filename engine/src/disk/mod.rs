//! The files of a program that plays (`87-files`), in the folder of its project (FILE-74): what a `File` reads, also
//! when it changes, and what a `CsvLog` and a `Folder` write.
//!
//! What was read last of each file is kept in a hidden folder beside them, so that it holds where the file cannot be
//! read when the program begins again (FILE-47).

mod watch;
mod writer;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::Value;
use crate::command::{State, Told};
use crate::compute::string_of;
use crate::content::log::Log;
use crate::device::{PATHS, plain};
use crate::play::{Contents, Incoming, Peripheral, Sent, Unreadable};
use watch::{Look, Place, Seen, Watch};
use writer::{Content, Files, Lines};

/// Where the last content is kept that could be read, from the folder of the project on.
const KEPT: &str = ".fugator/last-read";
/// How long the end of a run waits for each device until all is written.
const ENDS: Duration = Duration::from_secs(3);

/// The files of a program that plays.
pub(crate) struct Disk {
    /// The folder of the project; without one no file is read or written.
    folder: Option<PathBuf>,
    /// Whether anything is written, and read what a link in the folder says of another one.
    writes: bool,
    sources: Vec<Source>,
    /// What was read for the version that is to come.
    coming: Vec<Loaded>,
    logs: Vec<Written<Lines>>,
    folders: Vec<Written<(PathBuf, Files)>>,
    /// Writes down what was read last.
    keeper: Option<Files>,
}

/// A `File` of the program.
struct Source {
    of: Peripheral,
    /// The path as the program has it, for a message.
    path: String,
    /// Looks whether the file changes, if the program wants to know that.
    watch: Option<Watch>,
    /// What stood in the file when it could be read last, as long as nothing else stands there.
    holds: Option<Vec<u8>>,
    /// What is kept of it.
    kept: Option<Vec<u8>>,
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
    pub(crate) fn of(folder: Option<&Path>, writes: bool) -> Disk {
        Disk {
            folder: folder.map(Path::to_path_buf),
            writes,
            sources: Vec::new(),
            coming: Vec::new(),
            logs: Vec::new(),
            folders: Vec::new(),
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
        match self.writes || place.lies_there() {
            true => Ok(place),
            false => Err(format!("{path} leads out of the folder of the program")),
        }
    }

    /// Whether what a source reads is there and can be read (FILE-72), also where the program names no file.
    pub(crate) fn has(&self, of: &Peripheral) -> bool {
        let Some(path) = path_of(of) else { return true };
        let place = self.place(of).ok().filter(Place::is_written_so);
        place.is_some_and(|place| match path.is_empty() {
            true => false,
            false if of.options.contains_key(":folder") => place.whole().read_dir().is_ok(),
            false => place.look().is_some() && std::fs::File::open(place.whole()).is_ok(),
        })
    }

    /// Where a file of the program lies in which it writes.
    fn place_to_write(&self, of: &Peripheral) -> Result<PathBuf, String> {
        match self.writes {
            true => Ok(self.place(of)?.whole()),
            false => Err("no program writes a file here".to_string()),
        }
    }

    /// Where the last content of a file is kept, which has a name of its own there.
    fn kept(&self, of: &Peripheral) -> Option<(PathBuf, String)> {
        let path = plain(&path_of(of)?);
        let name = path.replace('%', "%25").replace('/', "%2F");
        Some((self.folder.as_ref()?.join(KEPT), name))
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
            let kept = self.kept(of);
            let kept = kept.and_then(|(folder, name)| std::fs::read(folder.join(name)).ok());
            let bytes = read.as_ref().and_then(|read| read.as_ref().ok()).cloned();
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
                is_open: problem.is_some().then_some(false),
            });
            told.extend(problem.map(|problem| is_now(&of.name, State::Gone(problem))));
        }
        let closed = before.iter().filter(|source| {
            let mut devices = devices.iter();
            devices.all(|of| of.name != source.of.name)
        });
        told.extend(closed.map(|source| is_now(&source.of.name, State::Closed)));
    }

    fn opens_logs(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.logs);
        for &of in devices {
            if let Some(same) = before.iter().position(|last| last.of == *of) {
                self.logs.push(before.swap_remove(same));
                continue;
            }
            // Lines of another table go on in the same file only behind those of the one before.
            let path = path_of(of).map(|path| plain(&path));
            let is_its_file = |last: &Written<Lines>| {
                last.by.is_ok() && path_of(&last.of).map(|path| plain(&path)) == path
            };
            let last = before.iter().position(is_its_file);
            let last = last.and_then(|last| before.swap_remove(last).by.ok());
            let log = Log::of(of);
            let head = log.head(&of.fields);
            let by = self.place_to_write(of).map(|place| match last {
                Some(lines) => {
                    lines.goes_on_as(log, head);
                    lines
                }
                None => Lines::into(place, log, head),
            });
            self.logs.push(Written {
                of: of.clone(),
                by,
                is_open: None,
            });
        }
        told.extend(closed(&before, devices));
        before
            .iter()
            .flat_map(|last| &last.by)
            .for_each(Lines::ends);
    }

    fn opens_folders(&mut self, devices: &[&Peripheral], told: &mut Vec<Told>) {
        let mut before = std::mem::take(&mut self.folders);
        for &of in devices {
            let same = before.iter().position(|last| last.of == *of);
            self.folders.push(match same {
                Some(same) => before.swap_remove(same),
                None => Written {
                    of: of.clone(),
                    by: self.place_to_write(of).map(|place| (place, Files::new())),
                    is_open: None,
                },
            });
        }
        told.extend(closed(&before, devices));
        before
            .iter()
            .flat_map(|last| &last.by)
            .for_each(|(_, files)| files.ends());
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
                            to_keep.push((source.of.clone(), bytes));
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
            .for_each(|(of, bytes)| self.keeps(&of, bytes));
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
            let written = folder.by.iter().flat_map(|(_, files)| files.written());
            let failed = written.filter_map(|(name, result)| Some((name, result.err()?)));
            told.extend(failed.map(|(name, reason)| Told::Missed {
                device: folder.of.name.clone(),
                message: name,
                reason,
            }));
        }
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
                let of = source.of.clone();
                let state = State::Open(source.path.clone());
                if let Some(bytes) = bytes.filter(|_| contents.is_whole) {
                    self.keeps(&of, bytes);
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

    /// Keeps what was read last of a file, unless it is kept already.
    fn keeps(&mut self, of: &Peripheral, bytes: Vec<u8>) {
        let Some((folder, name)) = self.kept(of).filter(|_| self.writes) else {
            return;
        };
        let source = self.sources.iter_mut();
        let source = source.into_iter().find(|source| source.of.name == of.name);
        let Some(source) = source.filter(|source| source.kept.as_ref() != Some(&bytes)) else {
            return;
        };
        source.kept = Some(bytes.clone());
        let keeper = self.keeper.get_or_insert_with(Files::new);
        // Where it cannot be kept, the next start does without it.
        let _ = keeper.takes(&folder, &name, Content::Bytes(bytes));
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
        let logs = std::mem::take(&mut self.logs);
        let folders = std::mem::take(&mut self.folders);
        let keeper = self.keeper.take();
        logs.iter().flat_map(|log| &log.by).for_each(Lines::ends);
        let files = folders.iter().flat_map(|folder| &folder.by);
        files.for_each(|(_, files)| files.ends());
        keeper.iter().for_each(Files::ends);
        let mut told = Vec::new();
        let until = Instant::now() + ENDS;
        let left = || until.saturating_duration_since(Instant::now());
        let missed = |of: &Peripheral, message: String, reason: String| Told::Missed {
            device: of.name.clone(),
            message,
            reason,
        };
        for Written { of, by, .. } in &logs {
            if let Some(count) = by.iter().find_map(|lines| lines.left(left())) {
                let reason = "the file could not be written".to_string();
                told.push(missed(of, format!("{count} lines"), reason));
            }
        }
        for Written { of, by, .. } in &folders {
            let Ok((_, files)) = by else { continue };
            let is_whole = files.are_written(left());
            let failed = files.written();
            let failed = failed.filter_map(|(file, result)| Some((file, result.err()?)));
            told.extend(failed.map(|(file, reason)| missed(of, file, reason)));
            if !is_whole {
                let reason = "they are not written yet".to_string();
                told.push(missed(of, "the last files".to_string(), reason));
            }
        }
        if let Some(keeper) = keeper {
            keeper.are_written(left());
        }
        told
    }
}

/// Says that these devices are closed, but for those with a name that the program still has.
fn closed<W>(before: &[Written<W>], devices: &[&Peripheral]) -> impl Iterator<Item = Told> {
    let is_left = |last: &&Written<W>| devices.iter().all(|of| of.name != last.of.name);
    let closed = before.iter().filter(is_left);
    closed.map(|last| is_now(&last.of.name, State::Closed))
}

impl<W> Written<W> {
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
