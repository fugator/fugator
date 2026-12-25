//! What an `Image` and an `Images` show: the pictures of files, laid on the rasters of the program. Of a folder only
//! those are unpacked that the program reads, and the ones beside them (FILE-37).

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};

use fugator::media::{Lies, Opened, Opening};
use fugator::medium::{Fit, Inside, Medium, Onto, Picture, Placed};

use crate::still::{self, unpacked};
use crate::{Read, guarded, locked, threads};

/// How many texels a raster has at most that is as large as the picture (`:size :original`): half a gigabyte of them.
const MOST: u64 = 1 << 25;
/// On how many rasters a single picture is kept.
const RASTERS: usize = 4;
/// How long a picture of a folder is kept that the program does not read any more, nor one beside it, at least.
const KEPT: Duration = Duration::from_millis(500);
/// How many threads look into the files of a folder at once: most of the time they wait for the disk.
const LOOKS: usize = 8;

/// Unpacks a file and lays its picture on this raster, or on one as large as itself.
fn laid(bytes: &[u8], size: Option<[u32; 2]>, fit: Fit, threads: usize) -> Result<Laid, String> {
    let still = unpacked(bytes)?;
    let size = size.unwrap_or(still.size());
    let onto = Onto { size, fit };
    Ok((onto, Arc::new(Placed::of(&still, onto, threads))))
}

fn opened(lies: &dyn Lies, name: Option<&str>) -> Result<fs::File, String> {
    lies.opens(name).map_err(|problem| problem.to_string())
}

/// The bytes of a file.
fn read(lies: &dyn Lies, name: Option<&str>) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let read = opened(lies, name)?.read_to_end(&mut bytes);
    read.map_err(|problem| problem.to_string())?;
    Ok(bytes)
}

/// A picture on a raster.
type Laid = (Onto, Arc<Placed>);

/// Refuses a picture that is too large for a raster of its own size.
fn is_not_too_large(size: [u32; 2], has_a_raster: bool) -> Result<(), String> {
    let [width, height] = size;
    match has_a_raster || u64::from(width) * u64::from(height) <= MOST {
        true => Ok(()),
        false => Err(format!(
            "{width} x {height} texels are too many for :size :original"
        )),
    }
}

/// A single picture: its file, from which it is unpacked again for a raster of another size.
struct Single {
    file: Vec<u8>,
    laid: Mutex<Vec<Laid>>,
}

impl fmt::Debug for Single {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Single").finish_non_exhaustive()
    }
}

/// Reads an `Image`.
pub(crate) fn image(of: &Opening<'_>) -> Result<Opened, String> {
    let file = read(&**of.lies, None)?;
    let size = still::size(opened(&**of.lies, None)?)?;
    is_not_too_large(size, of.size.is_some())?;
    let laid = Mutex::new(vec![laid(&file, of.size, of.fit, threads())?]);
    Ok(Opened {
        medium: Medium::image(size, Arc::new(Single { file, laid })),
        unreadable: Vec::new(),
    })
}

impl Inside for Single {
    fn stands(&self, number: usize, _onto: Onto, _every: u64) -> Option<usize> {
        Some(number)
    }

    fn placed(&self, _number: usize, onto: Onto) -> Option<Arc<Placed>> {
        let mut all = locked(&self.laid);
        if let Some((_, placed)) = all.iter().find(|of| of.0 == onto) {
            return Some(Arc::clone(placed));
        }
        // Another version of the program has a raster of another size.
        let laid = laid(&self.file, Some(onto.size), onto.fit, threads()).ok()?;
        let placed = Arc::clone(&laid.1);
        if all.len() == RASTERS {
            all.remove(0);
        }
        all.push(laid);
        Some(placed)
    }
}

/// The folders that are open, each with what is unpacked of it: when a file comes to a folder, the pictures that stand
/// go on.
#[derive(Debug, Default)]
pub(crate) struct Folders {
    open: Mutex<HashMap<PathBuf, Weak<Shared>>>,
}

/// A folder of pictures, and the threads that unpack them.
struct Folder {
    shared: Arc<Shared>,
}

struct Shared {
    folder: PathBuf,
    lies: Arc<dyn Lies>,
    /// Its files in the order of their places. The number of a picture is its place here.
    files: Vec<File>,
    /// Whether each picture lies on a raster as large as itself.
    is_original: bool,
    state: Mutex<State>,
    /// Told when there is something to unpack, or when all is over.
    wakes: Condvar,
}

#[derive(Clone)]
struct File {
    name: String,
    looks: Looks,
    /// How large the picture is, or why no one can read it.
    size: Result<[u32; 2], String>,
}

/// How a file looks from outside: how long it is, and when it was changed.
type Looks = Option<(u64, Option<SystemTime>)>;

#[derive(Default)]
struct State {
    pictures: Vec<Kept>,
    /// The files that turned out to be broken when they were unpacked, each with the reason, and those of them that no
    /// one was told of.
    broken: Vec<(usize, String)>,
    untold: Vec<(usize, String)>,
    /// How many ticks of `show` have begun, and in which of them the program read here last.
    tick: u64,
    last: u64,
    is_over: bool,
}

impl State {
    /// Drops the pictures that the program does not read any more, but those of the tick in which it read here last: it may
    /// go on there.
    fn forgets(&mut self) {
        let (now, tick, last) = (Instant::now(), self.tick, self.last);
        let is_over = |read: Read| read.tick != last && read.is_over(KEPT, now, tick);
        self.pictures.retain(|kept| !kept.read.is_some_and(is_over));
    }
}

/// A picture that is unpacked, or is to be.
struct Kept {
    number: usize,
    onto: Onto,
    /// When the program read it last, or the one beside it; none before it reads the first one.
    read: Option<Read>,
    /// Whether it read this one, and not only the one beside it.
    is_first: bool,
    is: Is,
}

enum Is {
    Asked,
    InWork,
    There(Arc<Placed>),
}

impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Shared");
        f.field("folder", &self.folder).finish_non_exhaustive()
    }
}

impl fmt::Debug for Folder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shared.fmt(f)
    }
}

fn looks(path: &Path) -> Looks {
    let of = fs::metadata(path).ok()?;
    Some((of.len(), of.modified().ok()))
}

impl Folders {
    /// Reads an `Images`: how large each of its pictures is, and the first one with those beside it.
    pub(crate) fn images(&self, of: &Opening<'_>) -> Result<Opened, String> {
        let before = locked(&self.open).get(of.path).and_then(Weak::upgrade);
        let files = files(of, before.as_deref());
        let shared = Shared {
            folder: of.path.to_path_buf(),
            lies: Arc::clone(of.lies),
            is_original: of.size.is_none(),
            state: Mutex::new(State {
                pictures: before.map_or_else(Vec::new, |before| before.go_on_in(&files)),
                ..State::default()
            }),
            files,
            wakes: Condvar::new(),
        };
        // The first picture, or the first behind the broken ones.
        while let Some(first) = shared.readable().next() {
            let size = of.size.or(shared.size_of(first));
            let onto = size.map(|size| Onto { size, fit: of.fit });
            let found = locked(&shared.state).broken.len();
            if let Some(onto) = onto {
                shared.asks(first, onto, None);
            }
            std::thread::scope(|scope| {
                for _ in 0..threads() {
                    scope.spawn(|| while shared.unpacks_one(false) {});
                }
            });
            if locked(&shared.state).broken.len() == found {
                break;
            }
        }
        let shared = Arc::new(shared);
        let unreadable = shared.are_unreadable();
        let mut open = locked(&self.open);
        open.retain(|_, folder| folder.strong_count() > 0);
        open.insert(of.path.to_path_buf(), Arc::downgrade(&shared));
        drop(open);
        for _ in 0..threads() {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || while shared.unpacks_one(true) {});
        }
        let names: Vec<String> = unreadable.iter().map(|of| of.0.clone()).collect();
        let size = shared.readable().next().and_then(|k| shared.size_of(k));
        let size = size.unwrap_or([1, 1]);
        let inside = Arc::new(Folder { shared });
        Ok(Opened {
            medium: Medium::images(of.files, &names, size, inside),
            unreadable,
        })
    }
}

/// The files of a folder, each with the size of its picture. What is known of one that looks as before stays.
fn files(of: &Opening<'_>, before: Option<&Shared>) -> Vec<File> {
    let mut known: HashMap<String, File> = HashMap::new();
    if let Some(before) = before {
        let files = before
            .files
            .iter()
            .map(|file| (file.name.clone(), file.clone()));
        known.extend(files.filter(|(_, file)| file.size.is_ok()));
        for (number, why) in &locked(&before.state).broken {
            if let Some(file) = known.get_mut(&before.files[*number].name) {
                file.size = Err(why.clone());
            }
        }
    }
    let look = |name: &String| {
        let path = of.path.join(name);
        let looks = looks(&path);
        if let Some(file) = known.get(name).filter(|file| file.looks == looks) {
            return file.clone();
        }
        let size = opened(&**of.lies, Some(name)).and_then(still::size);
        let size = size.and_then(|size| {
            is_not_too_large(size, of.size.is_some())?;
            Ok(size)
        });
        let name = name.clone();
        File { name, looks, size }
    };
    let part = of.files.len().div_ceil(LOOKS).max(1);
    std::thread::scope(|scope| {
        let parts = of.files.chunks(part);
        let looking = parts.map(|names| scope.spawn(move || names.iter().map(look).collect()));
        let looking: Vec<_> = looking.collect();
        let mut files = Vec::with_capacity(of.files.len());
        for part in looking {
            let part: Vec<File> = part
                .join()
                .unwrap_or_else(|why| std::panic::resume_unwind(why));
            files.extend(part);
        }
        files
    })
}

impl Shared {
    /// What the folder goes on with when it has these files now: the pictures that the program reads.
    fn go_on_in(&self, files: &[File]) -> Vec<Kept> {
        let state = locked(&self.state);
        let goes_on = state.pictures.iter().filter_map(|kept| {
            let file = &self.files[kept.number];
            let number = files.iter().position(|of| of.name == file.name)?;
            files[number].size.as_ref().ok()?;
            let is = match &kept.is {
                Is::There(placed) if files[number].looks == file.looks => {
                    Is::There(Arc::clone(placed))
                }
                _ => Is::Asked,
            };
            Some(Kept {
                number,
                onto: kept.onto,
                read: None,
                is_first: kept.is_first,
                is,
            })
        });
        goes_on.collect()
    }

    fn size_of(&self, number: usize) -> Option<[u32; 2]> {
        self.files.get(number)?.size.as_ref().ok().copied()
    }

    /// The numbers of the pictures that someone can read, as far as that is known.
    fn readable(&self) -> impl Iterator<Item = usize> {
        let broken: Vec<usize> = locked(&self.state).broken.iter().map(|of| of.0).collect();
        let is_readable = move |k: &usize| self.files[*k].size.is_ok() && !broken.contains(k);
        (0..self.files.len()).filter(is_readable)
    }

    /// The files that no one can read, each with the reason, once.
    fn are_unreadable(&self) -> Vec<(String, String)> {
        let of = self.files.iter();
        let mut all: Vec<(String, String)> = of
            .filter_map(|file| Some((file.name.clone(), file.size.as_ref().err()?.clone())))
            .collect();
        let broken = std::mem::take(&mut locked(&self.state).untold);
        all.extend(
            broken
                .into_iter()
                .map(|(k, why)| (self.files[k].name.clone(), why)),
        );
        all
    }

    /// Asks for a picture and for those beside it, and says whether it is there.
    /// `every`: after how many ticks of `show` the program may read it again; none before it reads here.
    fn asks(&self, number: usize, onto: Onto, every: Option<u64>) -> bool {
        let readable: Vec<usize> = self.readable().collect();
        let Ok(place) = readable.binary_search(&number) else {
            return false;
        };
        let count = readable.len();
        let beside = [(place + 1) % count, (place + count - 1) % count].map(|k| readable[k]);
        let mut state = locked(&self.state);
        let read = every.map(|every| Read {
            at: Instant::now(),
            tick: state.tick,
            every,
        });
        if read.is_some() {
            state.last = state.tick;
            for kept in &mut state.pictures {
                kept.read = kept.read.or(read);
            }
        }
        let mut is_there = false;
        for (k, number) in [number].into_iter().chain(beside).enumerate() {
            let size = self.size_of(number).filter(|_| self.is_original && k > 0);
            let onto = Onto {
                size: size.unwrap_or(onto.size),
                ..onto
            };
            let mut kept = state.pictures.iter_mut();
            match kept.find(|kept| kept.number == number && kept.onto == onto) {
                Some(kept) => {
                    kept.is_first |= k == 0;
                    kept.read = read;
                    is_there |= k == 0 && matches!(kept.is, Is::There(_));
                }
                None => state.pictures.push(Kept {
                    number,
                    onto,
                    read,
                    is_first: k == 0,
                    is: Is::Asked,
                }),
            }
        }
        state.forgets();
        if state
            .pictures
            .iter()
            .any(|kept| matches!(kept.is, Is::Asked))
        {
            self.wakes.notify_all();
        }
        is_there
    }

    /// Unpacks the picture that is needed first. When there is none, it waits for one, or says that there is none; also
    /// when all is over.
    fn unpacks_one(&self, waits: bool) -> bool {
        let mut state = locked(&self.state);
        let (number, onto, threads) = loop {
            if state.is_over {
                return false;
            }
            let asked = state.pictures.iter_mut();
            let asked = asked.filter(|kept| matches!(kept.is, Is::Asked));
            if let Some(kept) =
                asked.max_by_key(|kept| (kept.is_first, kept.read.map(|read| read.at)))
            {
                kept.is = Is::InWork;
                break (
                    kept.number,
                    kept.onto,
                    if kept.is_first { threads() } else { 1 },
                );
            }
            if !waits {
                return false;
            }
            state = self
                .wakes
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        };
        drop(state);
        let file = &self.files[number];
        let path = self.folder.join(&file.name);
        let read = read(&*self.lies, Some(&file.name));
        let lays = |bytes: Vec<u8>| laid(&bytes, Some(onto.size), onto.fit, threads);
        let unpacked = guarded(|| lays(read?));
        let mut state = locked(&self.state);
        match unpacked {
            Ok((_, placed)) => {
                let mut kept = state.pictures.iter_mut();
                if let Some(kept) = kept.find(|kept| kept.number == number && kept.onto == onto) {
                    kept.is = Is::There(placed);
                }
            }
            // One that someone is writing just now is read again when it is whole.
            Err(_) if looks(&path) != file.looks => {}
            Err(why) => {
                state.pictures.retain(|kept| kept.number != number);
                if state.broken.iter().all(|of| of.0 != number) {
                    state.broken.push((number, why.clone()));
                    state.untold.push((number, why));
                }
            }
        }
        true
    }
}

impl Inside for Folder {
    fn stands(&self, number: usize, onto: Onto, every: u64) -> Option<usize> {
        self.shared.size_of(number)?;
        let is_there = self.shared.asks(number, onto, Some(every));
        is_there.then_some(number)
    }

    fn ticks(&self) {
        let mut state = locked(&self.shared.state);
        state.tick += 1;
        state.forgets();
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        let state = locked(&self.shared.state);
        let mut kept = state.pictures.iter();
        let kept = kept.find(|kept| kept.number == number && kept.onto == onto)?;
        match &kept.is {
            Is::There(placed) => Some(Arc::clone(placed)),
            _ => None,
        }
    }

    fn size_of(&self, number: usize) -> Option<[u32; 2]> {
        self.shared.size_of(number)
    }

    fn unreadable(&self) -> Vec<(usize, String)> {
        std::mem::take(&mut locked(&self.shared.state).untold)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let mut state = locked(&self.shared.state);
        state.is_over = true;
        state.pictures.clear();
        drop(state);
        self.shared.wakes.notify_all();
    }
}
