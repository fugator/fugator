//! What the islands of a program that go on over a restart (STORE-22, STORE-24) leave to its next start: read once before
//! the first tick, and written beside the ticks for as long as the program plays.
//!
//! It is written again and again, and the engine may break off at any time, also with the computer. So it goes into three
//! files by turns, each of which says by its sums whether it is whole: the last one that is, is the one that counts. None
//! is written over that was written last, nor that of which it is known that it lies on the disk itself. A file stays
//! where it is and as large as it is, so that a disk has little to do and none that is full is in the way.
//!
//! A start that can do nothing with the last one, such as one with another `--size` or with another engine, sets it aside
//! before it writes its own: so the next one of the kind before finds it there.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Seek, SeekFrom, Write};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use super::watch::Place;
use super::writer::Todo;
use crate::play::Snapshot;

/// How many files take turns.
const SLOTS: usize = 3;
/// The file that is set aside.
const ASIDE: &str = "aside";
/// How often the last one is brought onto the disk itself, so that it is still there when the computer breaks off.
const SYNCS: Duration = Duration::from_secs(10);
/// How long it is until the next attempt where nothing can be written.
const PAUSE: Duration = Duration::from_secs(1);

/// How a file begins.
const MAGIC: [u8; 8] = *b"FUGATOR1";
/// Behind that stand the engine that has written it and six numbers.
const ENGINE: usize = Snapshot::ENGINE.len();
const HEAD: usize = MAGIC.len() + ENGINE + 6 * 8;

/// What stands in front of the text of the program and of the state of its islands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Head {
    engine: [u8; ENGINE],
    /// Of two the one with the greater number was written later.
    number: u64,
    /// How many bytes each has, and their sums.
    text: u64,
    state: u64,
    text_sum: u64,
    state_sum: u64,
}

impl Head {
    fn of(snapshot: &Snapshot, number: u64) -> Head {
        let mut engine = [0; ENGINE];
        engine.copy_from_slice(Snapshot::ENGINE.as_bytes());
        let (text, state) = (snapshot.text.as_bytes(), &snapshot.state);
        Head {
            engine,
            number,
            text: text.len() as u64,
            state: state.len() as u64,
            text_sum: sum(text),
            state_sum: sum(state),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut bytes = [&MAGIC[..], &self.engine].concat();
        for number in [
            self.number,
            self.text,
            self.state,
            self.text_sum,
            self.state_sum,
        ] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend(sum(&bytes).to_le_bytes());
        bytes
    }

    /// The head of these bytes; none where that is not whole.
    fn read(bytes: &[u8]) -> Option<Head> {
        let (head, its_sum) = bytes.get(..HEAD)?.split_at(HEAD - 8);
        let head = head.strip_prefix(&MAGIC)?;
        let (engine, numbers) = head.split_at(ENGINE);
        let mut numbers = numbers.chunks(8).map(number);
        let head = Head {
            engine: engine.try_into().ok()?,
            number: numbers.next()?,
            text: numbers.next()?,
            state: numbers.next()?,
            text_sum: numbers.next()?,
            state_sum: numbers.next()?,
        };
        (sum(&bytes[..HEAD - 8]) == number(its_sum)).then_some(head)
    }

    /// How long the file is.
    fn all(&self) -> u64 {
        HEAD as u64 + self.text + self.state
    }

    fn has_the_text_of(&self, other: &Head) -> bool {
        (self.text, self.text_sum) == (other.text, other.text_sum)
    }
}

/// The number that these bytes are, of which there are eight at most.
fn number(bytes: &[u8]) -> u64 {
    let mut all = [0; 8];
    all[..bytes.len()].copy_from_slice(bytes);
    u64::from_le_bytes(all)
}

/// A sum of all these bytes in their order. It tells what was written from what was broken off or has rotten, and is no
/// guard against anyone who means to change it.
fn sum(bytes: &[u8]) -> u64 {
    let with = |sum: u64, number: u64| {
        let sum = (sum ^ number).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        sum ^ sum >> 32
    };
    let (whole, rest) = bytes.as_chunks::<8>();
    let sum = whole.iter().fold(bytes.len() as u64, |sum, bytes| {
        with(sum, u64::from_le_bytes(*bytes))
    });
    with(sum, number(rest))
}

/// What lies in this folder, and with it what the files hold: none where nothing does, and else why it is of no use.
pub(super) fn reads(folder: &Place) -> (Option<Result<Snapshot, String>>, Before) {
    let mut before = Before::default();
    let mut last = None;
    let mut problem = None;
    for slot in 0..SLOTS {
        let bytes = match place(folder, slot).read() {
            None => continue,
            Some(Ok(bytes)) => bytes,
            Some(Err(why)) => {
                problem = Some(why);
                continue;
            }
        };
        let Some((head, snapshot)) = whole(bytes) else {
            problem.get_or_insert_with(|| "what was left is not whole".to_string());
            continue;
        };
        before.slots[slot] = Some(head);
        if before.last().is_some_and(|last| last == slot) {
            last = Some((head, snapshot));
        }
    }
    let found = match last {
        Some((head, _)) if head.engine != Snapshot::ENGINE.as_bytes() => {
            Some(Err("another engine has written what was left".to_string()))
        }
        Some((_, snapshot)) => Some(Ok(snapshot)),
        None => problem.map(Err),
    };
    (found, before)
}

/// What a run has set aside that could do nothing with it, if this engine can.
pub(super) fn reads_aside(folder: &Place) -> Option<Snapshot> {
    let (head, snapshot) = whole(aside(folder).read()?.ok()?)?;
    (head.engine == Snapshot::ENGINE.as_bytes()).then_some(snapshot)
}

/// What stands in a file, if it is all there.
fn whole(mut bytes: Vec<u8>) -> Option<(Head, Snapshot)> {
    let head = Head::read(&bytes)?;
    let text = usize::try_from(head.text).ok()?.checked_add(HEAD)?;
    let end = usize::try_from(head.state).ok()?.checked_add(text)?;
    if bytes.len() < end {
        return None;
    }
    bytes.truncate(end);
    let state = bytes.split_off(text);
    let text = bytes.split_off(HEAD);
    if [sum(&text), sum(&state)] != [head.text_sum, head.state_sum] {
        return None;
    }
    let text = Arc::from(String::from_utf8(text).ok()?);
    Some((head, Snapshot { text, state }))
}

fn place(folder: &Place, slot: usize) -> Place {
    folder.beside(format!("{}/{slot}", folder.path))
}

fn aside(folder: &Place) -> Place {
    folder.beside(format!("{}/{ASIDE}", folder.path))
}

/// What each of the files holds; none where it is not there or not whole.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Before {
    slots: [Option<Head>; SLOTS],
}

impl Before {
    /// The one that was written last.
    fn last(&self) -> Option<usize> {
        let slots = (0..SLOTS).filter(|&slot| self.slots[slot].is_some());
        slots.max_by_key(|&slot| self.slots[slot].map(|head| head.number))
    }

    /// Whether something is there.
    pub(super) fn is_any(&self) -> bool {
        self.slots.iter().any(Option::is_some)
    }
}

/// Writes down the last of what comes, in a thread of its own.
pub(super) struct Keeper {
    /// None where nothing is to be left any more.
    todo: Arc<Todo<Option<Snapshot>>>,
    /// What became of each that was tried. It ends with the thread.
    tried: Receiver<Result<(), String>>,
    /// Why nothing can be written, as it was told.
    fails: Option<String>,
}

impl Keeper {
    /// Writes into this folder, in which this lies; if the last of it was of no use, that is set aside.
    pub(super) fn into(folder: Place, before: Before, is_of_use: bool) -> Keeper {
        let todo = Todo::new();
        let (tells, tried) = channel();
        let does = Arc::clone(&todo);
        let slots = Slots {
            folder,
            to_set_aside: before.last().filter(|_| !is_of_use),
            synced: before.last(),
            before,
            files: Default::default(),
            synced_at: Instant::now(),
        };
        std::thread::spawn(move || writes(slots, &does, &tells));
        Keeper {
            todo,
            tried,
            fails: None,
        }
    }

    /// This is to stand there, whatever was still to be written.
    pub(super) fn takes(&self, snapshot: Option<Snapshot>) {
        self.todo.change(|held| {
            held.items.clear();
            held.items.push_back(snapshot);
        });
    }

    /// Why it cannot be written any more, or that it can be again, if that has changed since the last time.
    pub(super) fn changes(&mut self) -> Option<Result<(), String>> {
        let hangs = self.todo.held().hangs();
        let last = self.tried.try_iter().last();
        let now = match (last, hangs) {
            (_, true) => Err("the disk does not answer".to_string()),
            (Some(result), false) => result,
            (None, false) => return None,
        };
        let was = std::mem::replace(&mut self.fails, now.clone().err());
        (was != self.fails).then_some(now)
    }

    /// Nothing comes any more. What cannot be written is tried once more.
    pub(super) fn ends(&self) {
        self.todo.ends(true);
    }

    /// Why the last does not stand there, once it was tried or after this time.
    pub(super) fn left(&self, within: Duration) -> Result<(), String> {
        let until = Instant::now() + within;
        let mut last = Ok(());
        loop {
            match self
                .tried
                .recv_timeout(until.saturating_duration_since(Instant::now()))
            {
                Ok(result) => last = result,
                Err(RecvTimeoutError::Disconnected) => return last,
                Err(RecvTimeoutError::Timeout) => return Err("it is not written yet".to_string()),
            }
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.ends();
    }
}

fn writes(mut slots: Slots, todo: &Todo<Option<Snapshot>>, tells: &Sender<Result<(), String>>) {
    let tells = |written: io::Result<()>| {
        let is_written = written.is_ok();
        let _ = tells.send(written.map_err(|problem| problem.to_string()));
        is_written
    };
    while let Some(last) = todo.next(|items| (items.pop_back().flatten(), 1)) {
        let is_last = todo.held().is_over;
        let is_written = tells(match &last {
            Some(snapshot) => slots.takes(snapshot),
            None => slots.clear(),
        });
        todo.change(|held| {
            held.at_work = None;
            if !is_written && held.items.is_empty() {
                held.items.push_back(last);
            }
        });
        if !is_written {
            if is_last {
                return;
            }
            drop(todo.waits(PAUSE, |held| held.is_over));
        }
    }
    tells(slots.syncs());
}

/// The files, as the thread has them that writes them.
struct Slots {
    folder: Place,
    before: Before,
    /// Those that are open.
    files: [Option<File>; SLOTS],
    /// The one that lies on the disk itself, and since when.
    synced: Option<usize>,
    synced_at: Instant,
    /// The last one of the run before, where this one can do nothing with it.
    to_set_aside: Option<usize>,
}

impl Slots {
    fn takes(&mut self, snapshot: &Snapshot) -> io::Result<()> {
        self.sets_aside()?;
        let last = self.before.last();
        let free = (0..SLOTS).find(|&slot| Some(slot) != last && Some(slot) != self.synced);
        let slot = free.expect("two of three are not free at most");
        let number = last.and_then(|last| self.before.slots[last]);
        let head = Head::of(snapshot, number.map_or(0, |last| last.number + 1));
        // Until it is all there it is of no use.
        let was = self.before.slots[slot].take();
        let is_new = self.files[slot].is_none();
        let file = match &mut self.files[slot] {
            Some(file) => file,
            none => none.insert(opens(&place(&self.folder, slot))?),
        };
        let written = put(file, snapshot, &head, was.filter(|_| !is_new));
        if let Err(problem) = written {
            self.files[slot] = None;
            return Err(problem);
        }
        self.before.slots[slot] = Some(head);
        match self.synced.is_none() || self.synced_at.elapsed() >= SYNCS {
            true => self.syncs(),
            false => Ok(()),
        }
    }

    /// Brings the last one onto the disk itself.
    fn syncs(&mut self) -> io::Result<()> {
        let last = self.before.last().filter(|&last| self.synced != Some(last));
        if let Some(last) = last
            && let Some(file) = &self.files[last]
        {
            file.sync_data()?;
            (self.synced, self.synced_at) = (Some(last), Instant::now());
            // They are opened anew, in case someone has cleared the folder.
            self.files = Default::default();
        }
        Ok(())
    }

    fn sets_aside(&mut self) -> io::Result<()> {
        let Some(last) = self.to_set_aside else {
            return Ok(());
        };
        let [from, to] = [place(&self.folder, last), aside(&self.folder)];
        match fs::rename(from.whole(), to.whole()) {
            Err(problem) if problem.kind() != ErrorKind::NotFound => return Err(problem),
            _ => (self.to_set_aside, self.synced) = (None, None),
        }
        self.before.slots[last] = None;
        Ok(())
    }

    /// Nothing is left any more, but for what is set aside.
    fn clear(&mut self) -> io::Result<()> {
        self.sets_aside()?;
        (self.files, self.before, self.synced) = Default::default();
        for slot in 0..SLOTS {
            let place = place(&self.folder, slot);
            if !place.is_in_reach() {
                continue;
            }
            match fs::remove_file(place.whole()) {
                Err(problem) if problem.kind() != ErrorKind::NotFound => return Err(problem),
                _ => {}
            }
        }
        // Nothing of anyone else lies in it, or it stays.
        let _ = fs::remove_dir(self.folder.whole());
        Ok(())
    }
}

fn opens(place: &Place) -> io::Result<File> {
    if !place.is_in_reach() {
        return Err(io::Error::other(
            "a link leads out of the folder of the program",
        ));
    }
    if let Some((folder, _)) = place.parted() {
        fs::create_dir_all(folder.whole())?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    options.open(place.whole())
}

/// Puts it into a file in which something with this head stood, the head last.
fn put(file: &mut File, snapshot: &Snapshot, head: &Head, was: Option<Head>) -> io::Result<()> {
    file.seek(SeekFrom::Start(HEAD as u64))?;
    match was.is_some_and(|was| was.has_the_text_of(head)) {
        true => drop(file.seek(SeekFrom::Current(snapshot.text.len() as i64))?),
        false => file.write_all(snapshot.text.as_bytes())?,
    }
    file.write_all(&snapshot.state)?;
    if was.is_none_or(|was| was.all() != head.all()) {
        file.set_len(head.all())?;
    }
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&head.bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new folder for one test.
    fn folder(name: &str) -> Place {
        let name = format!("fugator-{}-snapshots-{name}", std::process::id());
        Place {
            folder: std::env::temp_dir().join(name),
            path: "left/a.fuga".to_string(),
            is_confined: false,
        }
    }

    fn slots(folder: &Place) -> Slots {
        let (_, before) = reads(folder);
        Slots {
            folder: folder.clone(),
            synced: before.last(),
            before,
            files: Default::default(),
            synced_at: Instant::now(),
            to_set_aside: None,
        }
    }

    /// The `k`th of several that are as long as each other or not, of two versions of a program.
    fn snapshot(k: u8) -> Snapshot {
        Snapshot {
            text: Arc::from(if k % 5 < 3 { "(eins)" } else { "zwei" }),
            state: vec![k; 40 + usize::from(k % 3) * 9],
        }
    }

    fn bytes(folder: &Place) -> [Option<Vec<u8>>; SLOTS] {
        std::array::from_fn(|slot| fs::read(place(folder, slot).whole()).ok())
    }

    /// STORE-24: whenever the engine breaks off, what was written before is there, also where only what lies on the disk
    /// itself is left.
    #[test]
    fn what_was_written_before_is_there_until_the_next_is() {
        let folder = folder("breaks-off");
        let mut writes = slots(&folder);
        for k in 0..20 {
            if k % 7 == 6 {
                // Another run of the program.
                writes = slots(&folder);
            }
            let (was, synced) = (bytes(&folder), writes.synced);
            writes.takes(&snapshot(k)).unwrap();
            assert_eq!(reads(&folder).0, Some(Ok(snapshot(k))));
            let is = bytes(&folder);
            let mut changed = (0..SLOTS).filter(|&slot| was[slot] != is[slot]);
            let slot = changed.next().unwrap();
            assert!(changed.next().is_none() && synced != Some(slot));
            // So far it came, and the head is the last.
            let new = is[slot].clone().unwrap();
            let old = was[slot].clone().unwrap_or_default();
            for end in HEAD..=new.len() {
                let mut half = old.clone();
                half.resize(old.len().max(end), 0);
                half[HEAD..end].copy_from_slice(&new[HEAD..end]);
                fs::write(place(&folder, slot).whole(), half).unwrap();
                let before = k.checked_sub(1).map(snapshot);
                assert_eq!(reads(&folder).0.and_then(Result::ok), before);
            }
            fs::write(place(&folder, slot).whole(), new).unwrap();
            if k % 4 == 3 {
                writes.syncs().unwrap();
                assert_eq!(writes.synced, Some(slot));
            }
        }
        // Whoever clears the folder while a program plays finds something there again.
        fs::remove_dir_all(folder.whole()).unwrap();
        for k in 20..23 {
            writes.syncs().unwrap();
            writes.takes(&snapshot(k)).unwrap();
        }
        assert_eq!(reads(&folder).0, Some(Ok(snapshot(22))));
        writes.clear().unwrap();
        assert!(reads(&folder).0.is_none() && !folder.whole().exists());
        fs::remove_dir_all(folder.folder).unwrap();
    }

    /// Only the engine that has written it reads it, and what it writes itself is later than that.
    #[test]
    fn another_engine_begins_anew() {
        let folder = folder("another");
        slots(&folder).takes(&snapshot(1)).unwrap();
        let path = place(&folder, 0).whole();
        let mut bytes = fs::read(&path).unwrap();
        bytes[MAGIC.len()] ^= 1;
        let its_sum = sum(&bytes[..HEAD - 8]);
        bytes[HEAD - 8..HEAD].copy_from_slice(&its_sum.to_le_bytes());
        fs::write(&path, &bytes).unwrap();
        let (left, before) = reads(&folder);
        assert!(left.unwrap().unwrap_err().contains("another engine") && before.is_any());
        slots(&folder).takes(&snapshot(2)).unwrap();
        assert_eq!(reads(&folder).0, Some(Ok(snapshot(2))));
        // What is not whole is no reason to begin with it.
        for slot in 0..SLOTS {
            if place(&folder, slot).whole().exists() {
                fs::write(place(&folder, slot).whole(), &bytes[..bytes.len() - 1]).unwrap();
            }
        }
        let (left, before) = reads(&folder);
        assert!(left.unwrap().unwrap_err().contains("not whole") && !before.is_any());
        fs::remove_dir_all(folder.folder).unwrap();
    }

    /// What a run can do nothing with is there again for one that can, after any number of others.
    #[test]
    fn what_is_of_no_use_is_set_aside() {
        let folder = folder("aside");
        let runs = |k: u8, is_of_use: bool| {
            let (_, before) = reads(&folder);
            let keeper = Keeper::into(folder.clone(), before, is_of_use);
            keeper.takes(Some(snapshot(k)));
            keeper.ends();
            assert_eq!(keeper.left(Duration::from_secs(60)), Ok(()));
            assert_eq!(reads(&folder).0, Some(Ok(snapshot(k))));
        };
        runs(1, true);
        runs(2, true);
        assert!(reads_aside(&folder).is_none());
        runs(3, false);
        assert_eq!(reads_aside(&folder), Some(snapshot(2)));
        // The one that goes on with that sets aside what lay there in its place.
        runs(4, false);
        assert_eq!(reads_aside(&folder), Some(snapshot(3)));
        runs(5, true);
        let mut writes = slots(&folder);
        writes.clear().unwrap();
        assert!(reads(&folder).0.is_none());
        assert_eq!(reads_aside(&folder), Some(snapshot(3)));
        fs::remove_dir_all(folder.folder).unwrap();
    }

    /// A disk that cannot be written is told once, and the last one stands there once it can.
    #[test]
    fn the_last_is_written_once_it_can_be() {
        let folder = folder("full");
        fs::create_dir_all(&folder.folder).unwrap();
        let in_the_way = folder.folder.join("left");
        fs::write(&in_the_way, "").unwrap();
        let mut keeper = Keeper::into(folder.clone(), Before::default(), true);
        let waits = |keeper: &mut Keeper| {
            let begun = Instant::now();
            loop {
                if let Some(changed) = keeper.changes() {
                    return changed;
                }
                assert!(begun.elapsed() < Duration::from_secs(60));
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        keeper.takes(Some(snapshot(1)));
        assert!(waits(&mut keeper).is_err());
        keeper.takes(Some(snapshot(2)));
        fs::remove_file(in_the_way).unwrap();
        assert_eq!(waits(&mut keeper), Ok(()));
        keeper.takes(Some(snapshot(3)));
        keeper.ends();
        assert_eq!(keeper.left(Duration::from_secs(60)), Ok(()));
        assert_eq!(reads(&folder).0, Some(Ok(snapshot(3))));
        fs::remove_dir_all(folder.folder).unwrap();
    }
}
