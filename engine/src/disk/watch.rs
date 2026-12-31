//! A file or a folder that is read anew when it changes (FILE-63, FILE-64, FILE-66). No system says by itself that a file has
//! changed, on none in the same way, so it is looked at again and again.

use std::hash::{DefaultHasher, Hash, Hasher};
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

/// How a file looks from outside: its length and when it was written; none where it is not there. Of a folder it is a
/// number that is another one when something has changed in it.
pub(super) type Look = Option<(u64, Option<SystemTime>)>;

/// Where a file lies: in this folder, under this path.
#[derive(Clone, Debug)]
pub(super) struct Place {
    pub(super) folder: PathBuf,
    /// Its parts, with `/` between them.
    pub(super) path: String,
    /// Whether nothing on the way to it may lead out of the folder: such a file is as one that is not there.
    pub(super) is_confined: bool,
}

impl Place {
    pub(super) fn whole(&self) -> PathBuf {
        self.folder.join(&self.path)
    }

    /// Another place in the same folder.
    pub(super) fn beside(&self, path: String) -> Place {
        Place {
            folder: self.folder.clone(),
            path,
            is_confined: self.is_confined,
        }
    }

    /// The folder in which it lies, and its name there.
    pub(super) fn parted(&self) -> Option<(Place, &str)> {
        let (path, name) = self.path.rsplit_once('/')?;
        Some((self.beside(path.to_string()), name))
    }

    /// Whether the program may read and write what lies there. A link may come there at any time.
    pub(super) fn is_in_reach(&self) -> bool {
        !self.is_confined || self.lies_there()
    }

    pub(super) fn look(&self) -> Look {
        if !self.is_in_reach() {
            return None;
        }
        let of = self.whole().metadata().ok().filter(|of| of.is_file())?;
        Some((of.len(), of.modified().ok()))
    }

    /// How it looks where it is a folder of which these files count, from their names on.
    pub(super) fn look_at_all(&self, counts: fn(&str) -> bool) -> Look {
        let mut files: Vec<_> = self.files(counts)?.into_iter().collect();
        files.sort_unstable();
        let mut hasher = DefaultHasher::new();
        for name in files {
            let of = self.whole().join(&name).metadata().ok();
            (name, of.map(|of| (of.len(), of.modified().ok()))).hash(&mut hasher);
        }
        Some((hasher.finish(), None))
    }

    /// The names of the files that lie in this folder itself and count; none where it is no folder.
    pub(super) fn files(&self, counts: fn(&str) -> bool) -> Option<Vec<String>> {
        if !self.is_in_reach() {
            return None;
        }
        let entries = self.whole().read_dir().ok()?.flatten();
        let files = entries.filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            // Whether it is one, a link says only where it leads.
            let file = || self.beside(format!("{}/{name}", self.path));
            let is_one = || entry.path().is_file() && file().is_in_reach();
            (counts(&name) && is_one()).then_some(name)
        });
        Some(files.collect())
    }

    /// What is in the file, or why it cannot be read; none where it is not there.
    pub(super) fn read(&self) -> Option<Result<Vec<u8>, String>> {
        if !self.is_in_reach() || self.is_no_other().is_err() {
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
    fn lies_there(&self) -> bool {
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

/// How something is looked at and read.
pub(super) trait Reads: Send + 'static {
    /// What comes of it.
    type Of: Send;

    fn look(&self) -> Look;

    /// What stands there, or why it cannot be read; none where it is not there.
    fn reads(&self) -> Option<Result<Self::Of, String>>;

    /// How long it is between two looks.
    fn every(&self) -> Duration {
        LOOK
    }

    /// After how long it is read once more although it looks the same, now that it could be read or not, or that it
    /// has just changed.
    fn again(&self, is_read: Option<bool>) -> Option<Duration>;

    /// Whether this, or that it cannot be read, is what was read the last time.
    fn is_as_before(&mut self, of: Option<&Self::Of>) -> bool;
}

/// The bytes of a file, and those that were read last.
pub(super) struct Bytes(pub(super) Place, pub(super) Option<Vec<u8>>);

impl Reads for Bytes {
    type Of = Vec<u8>;

    fn look(&self) -> Look {
        self.0.look()
    }

    fn reads(&self) -> Option<Result<Vec<u8>, String>> {
        self.0.read()
    }

    fn again(&self, is_read: Option<bool>) -> Option<Duration> {
        match is_read {
            None => Some(COARSE),
            Some(is_read) => (!is_read).then_some(AGAIN),
        }
    }

    fn is_as_before(&mut self, of: Option<&Vec<u8>>) -> bool {
        let is_the_same = self.1.as_ref() == of;
        self.1 = of.cloned();
        is_the_same
    }
}

/// What someone who looks at a file sees when it has changed.
#[derive(Debug)]
pub(super) enum Seen<Of> {
    /// This stands in it now, and whether it has rested.
    Holds(Result<Of, String>, bool),
    /// It is not there any more.
    Gone,
}

/// Looks at a file from its own thread, until it is dropped.
#[derive(Debug)]
pub(super) struct Watch<Of> {
    seen: Receiver<Seen<Of>>,
    is_over: Arc<AtomicBool>,
}

impl<Of: Send + 'static> Watch<Of> {
    /// From a file that looked so when it was read.
    pub(super) fn begins(of: impl Reads<Of = Of>, looked: Look) -> Watch<Of> {
        // Who does not take what is seen gets less of it.
        let (send, seen) = sync_channel(1);
        let is_over = Arc::new(AtomicBool::new(false));
        let ends = Arc::clone(&is_over);
        std::thread::spawn(move || looks_at(of, looked, &send, &ends));
        Watch { seen, is_over }
    }

    /// What was seen since the last time.
    pub(super) fn sees(&self) -> impl Iterator<Item = Seen<Of>> {
        self.seen.try_iter()
    }
}

impl<Of> Drop for Watch<Of> {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
    }
}

fn looks_at<R: Reads>(
    mut of: R,
    mut looked: Look,
    send: &SyncSender<Seen<R::Of>>,
    is_over: &AtomicBool,
) {
    let begun = Instant::now();
    let mut was_there = looked.is_some();
    let mut rests = Rests::default();
    let mut again = of.again(None);
    loop {
        std::thread::sleep(of.every());
        if is_over.load(Ordering::Relaxed) {
            return;
        }
        let (now, looks) = (begun.elapsed(), of.look());
        let has_changed = looks != looked;
        looked = looks;
        if has_changed {
            again = of.again(None).map(|after| now + after);
        }
        let taken = rests.sees(now, has_changed);
        let is_again = taken.is_none() && again.take_if(|at| *at <= now).is_some();
        let Some(is_whole) = taken.or(is_again.then_some(true)) else {
            continue;
        };
        let holds = of.reads();
        // Someone has written it meanwhile: the next look sees that.
        if of.look() != looked {
            continue;
        }
        if let Some(after) = holds
            .as_ref()
            .and_then(|holds| of.again(Some(holds.is_ok())))
        {
            again = Some(now + after);
        }
        let is_as_before = of.is_as_before(holds.as_ref().and_then(|of| of.as_ref().ok()));
        if is_again && is_as_before || holds.is_none() && !was_there {
            continue;
        }
        was_there = holds.is_some() || !is_whole;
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
            is_confined: false,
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

    /// FILE-63: it is looked at often enough to see when it rests, and not without a pause between two looks.
    #[test]
    fn there_is_a_pause_between_two_looks() {
        let place = Place {
            folder: PathBuf::new(),
            path: "a.csv".to_string(),
            is_confined: false,
        };
        let every = Bytes(place, None).every();
        assert!(!every.is_zero() && 2 * every < PAUSE, "{every:?}");
    }

    /// Only what is not as it was read last is something new.
    #[test]
    fn what_was_read_before_is_nothing_new() {
        let place = Place {
            folder: PathBuf::new(),
            path: "a.csv".to_string(),
            is_confined: false,
        };
        let [one, other] = [b"1".to_vec(), b"2".to_vec()];
        let mut of = Bytes(place, Some(one.clone()));
        for (read, is_as_before) in [
            (Some(&one), true),
            (Some(&other), false),
            (Some(&other), true),
            (None, false),
            (None, true),
            (Some(&other), false),
            (Some(&one), false),
        ] {
            assert_eq!(of.is_as_before(read), is_as_before, "{read:?}");
        }
    }

    /// Nobody looks at a file any more once nobody asks what stands there.
    #[test]
    fn who_is_not_asked_stops_looking() {
        /// A file in which nothing ever changes.
        struct Still {
            /// It goes with the thread that looks.
            _one: Arc<()>,
        }

        impl Reads for Still {
            type Of = ();

            fn look(&self) -> Look {
                None
            }

            fn reads(&self) -> Option<Result<(), String>> {
                None
            }

            fn every(&self) -> Duration {
                Duration::from_millis(1)
            }

            fn again(&self, _: Option<bool>) -> Option<Duration> {
                None
            }

            fn is_as_before(&mut self, _: Option<&()>) -> bool {
                true
            }
        }

        let one = Arc::new(());
        let still = Still {
            _one: Arc::clone(&one),
        };
        let watch = Watch::begins(still, None);
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(Arc::strong_count(&one), 2, "it goes on until then");
        drop(watch);
        let begun = Instant::now();
        while Arc::strong_count(&one) > 1 {
            assert!(begun.elapsed() < Duration::from_secs(20), "it still looks");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
