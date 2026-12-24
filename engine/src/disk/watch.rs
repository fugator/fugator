//! A file that is read anew when it changes (FILE-63, FILE-64, FILE-66). No system says by itself that a file has
//! changed, on none in the same way, so it is looked at again and again.

use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant, SystemTime};

/// How long it is between two looks.
const LOOK: Duration = Duration::from_millis(20);
/// How long a file rests before it is read (FILE-63).
const PAUSE: Duration = Duration::from_millis(500);
/// How long a file changes without such a pause until each change is read (FILE-64).
const LONG: Duration = Duration::from_secs(2);
/// After how long a file that could not be read is tried again: whether someone may read it, no look tells.
const AGAIN: Duration = Duration::from_secs(1);
/// After how long a file is read once more: some disks tell only every other second when it was written.
const COARSE: Duration = Duration::from_millis(2500);

/// How a file looks from outside: its length and when it was written; none where it is not there.
pub(super) type Look = Option<(u64, Option<SystemTime>)>;

/// Where a file lies: in this folder, under this path.
#[derive(Clone, Debug)]
pub(super) struct Place {
    pub(super) folder: PathBuf,
    /// Its parts, with `/` between them.
    pub(super) path: String,
}

impl Place {
    pub(super) fn whole(&self) -> PathBuf {
        self.folder.join(&self.path)
    }

    /// The folder in which it lies, and its name there.
    pub(super) fn parted(&self) -> Option<(Place, &str)> {
        let (path, name) = self.path.rsplit_once('/')?;
        let folder = Place {
            folder: self.folder.clone(),
            path: path.to_string(),
        };
        Some((folder, name))
    }

    pub(super) fn look(&self) -> Look {
        let of = self.whole().metadata().ok().filter(|of| of.is_file())?;
        Some((of.len(), of.modified().ok()))
    }

    /// What is in the file, or why it cannot be read; none where it is not there.
    pub(super) fn read(&self) -> Option<Result<Vec<u8>, String>> {
        if self.is_no_other().is_err() {
            return None;
        }
        match std::fs::read(self.whole()) {
            Ok(bytes) => Some(Ok(bytes)),
            Err(problem) if problem.kind() == ErrorKind::NotFound => None,
            Err(problem) => Some(Err(problem.to_string())),
        }
    }

    /// Whether a system for which capital and small letters are alike would take another file for this one (FILE-75).
    pub(super) fn is_no_other(&self) -> io::Result<()> {
        match cfg!(any(windows, target_vendor = "apple")) && !self.is_written_so() {
            true => Err(io::Error::other(
                "its name stands there with other capital letters",
            )),
            false => Ok(()),
        }
    }

    /// Whether nothing on the way to it is called the same but for capital and small letters (FILE-75).
    pub(super) fn is_written_so(&self) -> bool {
        let mut folder = self.folder.clone();
        self.path.split('/').all(|part| {
            let entries = std::fs::read_dir(&folder).into_iter().flatten().flatten();
            let names = entries.map(|entry| entry.file_name().to_string_lossy().into_owned());
            let small = part.to_lowercase();
            let same: Vec<String> = names.filter(|name| name.to_lowercase() == small).collect();
            folder.push(part);
            same.is_empty() || same.iter().any(|name| name == part)
        })
    }

    /// Whether it lies in the folder and no link on the way leads elsewhere, as far as there is something.
    pub(super) fn lies_there(&self) -> bool {
        let Ok(folder) = self.folder.canonicalize() else {
            return false;
        };
        let whole = self.whole();
        let mut way = whole.ancestors();
        let there = way.find(|path| path.symlink_metadata().is_ok());
        let there = there.and_then(|path| path.canonicalize().ok());
        there.is_some_and(|path| path.starts_with(folder))
    }
}

/// What someone who looks at a file sees when it has changed.
#[derive(Debug)]
pub(super) enum Seen {
    /// This stands in it now, and whether it has rested.
    Holds(Result<Vec<u8>, String>, bool),
    /// It is not there any more.
    Gone,
}

/// Looks at a file from its own thread, until it is dropped.
#[derive(Debug)]
pub(super) struct Watch {
    seen: Receiver<Seen>,
    is_over: Arc<AtomicBool>,
}

impl Watch {
    /// From a file that looked so when it was read, and held this.
    pub(super) fn begins(place: Place, looked: Look, held: Option<Vec<u8>>) -> Watch {
        // Who does not take what is seen gets less of it.
        let (send, seen) = sync_channel(1);
        let is_over = Arc::new(AtomicBool::new(false));
        let ends = Arc::clone(&is_over);
        std::thread::spawn(move || looks_at(&place, looked, held, &send, &ends));
        Watch { seen, is_over }
    }

    /// What was seen since the last time.
    pub(super) fn sees(&self) -> impl Iterator<Item = Seen> {
        self.seen.try_iter()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
    }
}

fn looks_at(
    place: &Place,
    mut looked: Look,
    mut held: Option<Vec<u8>>,
    send: &SyncSender<Seen>,
    is_over: &AtomicBool,
) {
    let begun = Instant::now();
    let mut was_there = looked.is_some();
    let mut rests = Rests::default();
    let mut again = Some(COARSE);
    loop {
        std::thread::sleep(LOOK);
        if is_over.load(Ordering::Relaxed) {
            return;
        }
        let (now, looks) = (begun.elapsed(), place.look());
        let has_changed = looks != looked;
        looked = looks;
        if has_changed {
            again = Some(now + COARSE);
        }
        let taken = rests.sees(now, has_changed);
        let is_again = taken.is_none() && again.take_if(|at| *at <= now).is_some();
        let Some(is_whole) = taken.or(is_again.then_some(true)) else {
            continue;
        };
        let holds = place.read();
        // Someone has written it meanwhile: the next look sees that.
        if place.look() != looked {
            continue;
        }
        if matches!(holds, Some(Err(_))) {
            again = Some(now + AGAIN);
        }
        let bytes = holds.as_ref().and_then(|of| of.as_ref().ok());
        if is_again && bytes == held.as_ref() || holds.is_none() && !was_there {
            continue;
        }
        was_there = holds.is_some() || !is_whole;
        held = bytes.cloned();
        let seen = match holds {
            Some(holds) => Seen::Holds(holds, is_whole),
            None if is_whole => Seen::Gone,
            None => continue,
        };
        if send.send(seen).is_err() {
            return;
        }
    }
}

/// When a file that changes is read.
#[derive(Debug, Default)]
struct Rests {
    /// When the changes began that no pause parts, and the last of them.
    row: Option<(Duration, Duration)>,
    /// The last one was not read after a pause yet.
    is_due: bool,
}

impl Rests {
    /// Whether to read the file now, at which it has just changed or not, and whether it has rested then.
    fn sees(&mut self, now: Duration, has_changed: bool) -> Option<bool> {
        let since = |at: Duration| now.saturating_sub(at);
        if has_changed {
            let goes_on = self.row.filter(|(_, last)| since(*last) < PAUSE);
            let first = goes_on.map_or(now, |(first, _)| first);
            self.row = Some((first, now));
            self.is_due = true;
            return (since(first) >= LONG).then_some(false);
        }
        let has_rested = self.row.is_some_and(|(_, last)| since(last) >= PAUSE);
        let is_over = self.is_due && has_rested;
        self.is_due &= !is_over;
        is_over.then_some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When a file that changes at these times is read, in milliseconds.
    fn read_at(changes: &[u64]) -> Vec<(u64, bool)> {
        let mut rests = Rests::default();
        let looks = 0..=changes.last().unwrap() + 3000;
        let reads = looks.filter_map(|at| {
            let is_whole = rests.sees(Duration::from_millis(at), changes.contains(&at))?;
            Some((at, is_whole))
        });
        reads.collect()
    }

    /// FILE-63, FILE-64.
    #[test]
    fn a_file_is_read_when_it_rests_or_changes_for_long() {
        let at = |of: u64| Duration::from_millis(of);
        for (every, until) in [
            (10, 5000),
            (100, 1900),
            (100, 2300),
            (499, 4000),
            (501, 3000),
        ] {
            let changes: Vec<u64> = (0..=until).step_by(every).collect();
            let last = *changes.last().unwrap();
            let reads = read_at(&changes);
            // Always once at the end.
            assert_eq!(reads.last(), Some(&(last + 500, true)));
            let (rested, others): (Vec<_>, Vec<_>) = reads.into_iter().partition(|of| of.1);
            let has_pauses = at(every as u64) >= PAUSE;
            assert_eq!(rested.len(), if has_pauses { changes.len() } else { 1 });
            // From two seconds on every change.
            let late = changes.iter().filter(|&&of| at(of) >= LONG && !has_pauses);
            assert!(others.iter().map(|of| of.0).eq(late.copied()));
        }
    }

    /// FILE-75, and whatever links there are.
    #[test]
    fn a_place_is_written_as_it_is_called() {
        let folder = std::env::temp_dir().join(format!("fugator-{}-place", std::process::id()));
        std::fs::create_dir_all(folder.join("Fotos")).unwrap();
        std::fs::write(folder.join("Fotos/a.csv"), "").unwrap();
        let place = |path: &str| Place {
            folder: folder.clone(),
            path: path.to_string(),
        };
        for (path, is) in [
            ("Fotos/a.csv", true),
            ("Fotos/A.csv", false),
            ("fotos/a.csv", false),
            ("Fotos/b.csv", true),
        ] {
            assert_eq!(place(path).is_written_so(), is, "{path}");
            assert!(place(path).lies_there());
        }
        #[cfg(unix)]
        for (link, to) in [
            ("out", ".."),
            ("nowhere", "../nothing/there"),
            ("in", "Fotos"),
        ] {
            std::os::unix::fs::symlink(to, folder.join(link)).unwrap();
            assert_eq!(place(&format!("{link}/b.csv")).lies_there(), link == "in");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
