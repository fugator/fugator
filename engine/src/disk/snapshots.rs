//! What the islands of a program that go on over a restart (STORE-22, STORE-24) leave to its next start: read once before
//! the first tick, and written beside the ticks for as long as the program plays.
//!
//! It is written again and again, and the engine may break off at any time, also with the computer. So it goes into four
//! files by turns, each of which says by its sums whether it is whole: the last one that is, is the one that counts. None
//! is written over that was written last, nor that of which it is known that it lies on the disk itself, or that is on its
//! way there. A file stays where it is and about as large as it is, so that a disk has little to do and none that is full
//! is in the way.
//!
//! What the ticks say between two of them ([`Host::notes`](crate::play::Host::notes)) goes behind the last one, each with a
//! sum of its own. It counts up to the first that is not whole or was not written for that one: something older may stand
//! there. As long as a large one is being written, that goes on behind the one before it.
//!
//! A start that can do nothing with the last one, such as one with another `--size` or with another engine, sets it aside
//! before it writes its own: so the next one of the kind before finds it there.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Seek, SeekFrom, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::watch::Place;
use super::writer::Todo;
use crate::play::Snapshot;

/// How many files take turns.
const SLOTS: usize = 4;
/// The file that is set aside.
const ASIDE: &str = "aside";
/// How often the last one is brought onto the disk itself, so that it is still there when the computer breaks off.
const SYNCS: Duration = Duration::from_secs(10);
/// How long it is until the next attempt where nothing can be written.
const PAUSE: Duration = Duration::from_secs(1);
/// How long a tick waits at most until what it leaves is written: a part of the time that it has.
const WAITS: Duration = Duration::from_millis(2);
/// And how long the show waits for that before its first messages.
const WAITS_AT_FIRST: Duration = Duration::from_secs(2);
/// How many times as long as what stands in it a file may be before it is cut off.
const FAR: u64 = 3;
/// How many bytes are written at once, so that what a tick says meanwhile does not wait long.
const AT_ONCE: usize = 1 << 18;

/// How a file begins.
const MAGIC: [u8; 8] = *b"FUGATOR1";
/// Behind that stand the engine that has written it and six numbers.
const ENGINE: usize = Snapshot::ENGINE.len();
const HEAD: usize = MAGIC.len() + ENGINE + 6 * 8;
/// What stands in front of what a tick has said: the number of the file, how many are there before it, how many bytes it
/// has, and the sum of all that.
const TICK: usize = 4 * 8;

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
pub(crate) fn sum(bytes: &[u8]) -> u64 {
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

/// What a tick has said as it stands in the file with this number behind so many others.
fn framed(tick: &[u8], number: u64, before: u64) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(TICK + tick.len());
    for number in [number, before, tick.len() as u64, 0] {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend(tick);
    let its_sum = sum(&bytes);
    bytes[TICK - 8..TICK].copy_from_slice(&its_sum.to_le_bytes());
    bytes
}

/// What the ticks have said that stands here behind the snapshot of this number.
fn ticks(mut bytes: &[u8], of: u64) -> Vec<Vec<u8>> {
    let mut ticks = Vec::new();
    while let Some((head, rest)) = bytes.split_at_checked(TICK) {
        let many = usize::try_from(number(&head[2 * 8..3 * 8])).ok();
        let Some((tick, rest)) = many.and_then(|many| rest.split_at_checked(many)) else {
            break;
        };
        if number(&head[..8]) != of
            || bytes[..TICK + tick.len()] != framed(tick, of, ticks.len() as u64)
        {
            break;
        }
        ticks.push(tick.to_vec());
        bytes = rest;
    }
    ticks
}

/// What stands in a file, if it is all there.
fn whole(mut bytes: Vec<u8>) -> Option<(Head, Snapshot)> {
    let head = Head::read(&bytes)?;
    let text = usize::try_from(head.text).ok()?.checked_add(HEAD)?;
    let end = usize::try_from(head.state).ok()?.checked_add(text)?;
    if bytes.len() < end {
        return None;
    }
    let journal = ticks(&bytes[end..], head.number);
    bytes.truncate(end);
    let state = bytes.split_off(text);
    let text = bytes.split_off(HEAD);
    if [sum(&text), sum(&state)] != [head.text_sum, head.state_sum] {
        return None;
    }
    let text = Arc::from(String::from_utf8(text).ok()?);
    let snapshot = Snapshot {
        text,
        state,
        journal,
    };
    Some((head, snapshot))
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

/// What is to be written.
#[derive(Debug)]
enum Item {
    /// None where nothing is to be left any more.
    Snapshot(Option<Snapshot>),
    /// What a tick says behind it.
    Tick(Vec<u8>),
}

/// How many of the items that were handed over stand in a file, or have been overtaken by one that does; none while nothing
/// can be written.
#[derive(Debug)]
struct Stand {
    many: Mutex<Option<u64>>,
    has_changed: Condvar,
}

impl Stand {
    fn held(&self) -> MutexGuard<'_, Option<u64>> {
        self.many.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is(&self, now: Option<u64>) {
        let mut many = self.held();
        *many = now.max(*many).filter(|_| now.is_some());
        self.has_changed.notify_all();
    }

    /// Waits until so many do, but not for longer than this, and not where nothing can be written.
    fn waits(&self, for_so_many: u64, long: Duration) {
        let is_less = |many: &mut Option<u64>| many.is_some_and(|many| many < for_so_many);
        let waited = self
            .has_changed
            .wait_timeout_while(self.held(), long, is_less);
        drop(waited);
    }
}

/// Writes down what comes, in a thread of its own.
pub(super) struct Keeper {
    /// Each with how many have come up to it.
    todo: Arc<Todo<(u64, Item)>>,
    come: u64,
    stand: Arc<Stand>,
    /// How many were to stand there when a tick waited for them the last time.
    awaited: u64,
    /// What became of each that was tried. It ends with the thread.
    tried: Receiver<Result<(), String>>,
    /// Why nothing can be written, as it was told.
    fails: Option<String>,
}

impl Keeper {
    /// Writes into this folder, in which this lies; if the last of it was of no use, that is set aside.
    pub(super) fn into(folder: Place, before: Before, is_of_use: bool) -> Keeper {
        let stand = Stand {
            many: Mutex::new(Some(0)),
            has_changed: Condvar::new(),
        };
        let (todo, stand) = (Todo::new(), Arc::new(stand));
        let (tells, tried) = channel();
        let (does, stands) = (Arc::clone(&todo), Arc::clone(&stand));
        let slots = Slots {
            folder,
            to_set_aside: before.last().filter(|_| !is_of_use),
            synced: before.last(),
            before,
            files: Default::default(),
            behind: None,
            synced_at: Instant::now(),
            syncing: None,
        };
        thread::spawn(move || writes(slots, (&does, &stands), &tells));
        Keeper {
            todo,
            come: 0,
            stand,
            awaited: 0,
            tried,
            fails: None,
        }
    }

    /// This is to stand there from now on.
    pub(super) fn takes(&mut self, snapshot: Option<Snapshot>) {
        self.come += 1;
        let item = (self.come, Item::Snapshot(snapshot));
        self.todo.change(|held| {
            // What the ticks have said since the one before stands behind that until this one is there. Where that is still
            // to be written itself, the disk is too slow for both.
            let is_snapshot = |(_, item): &(u64, Item)| matches!(item, Item::Snapshot(_));
            if held.items.iter().any(is_snapshot) {
                held.items.clear();
            }
            held.items.push_back(item);
        });
    }

    /// And this behind it.
    pub(super) fn notes(&mut self, tick: Vec<u8>) {
        self.come += 1;
        self.todo.adds((self.come, Item::Tick(tick)));
    }

    /// Waits for a short time until all of that is written, if the last wait was not in vain; the first time for longer.
    pub(super) fn stands(&mut self, is_the_first_time: bool) {
        if *self.stand.held() >= Some(self.awaited) {
            self.awaited = self.come;
            let long = if is_the_first_time {
                WAITS_AT_FIRST
            } else {
                WAITS
            };
            self.stand.waits(self.come, long);
        }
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

fn writes(
    mut slots: Slots,
    (todo, stand): (&Todo<(u64, Item)>, &Stand),
    tells: &Sender<Result<(), String>>,
) {
    let tells = |written: io::Result<()>| {
        let is_written = written.is_ok();
        let _ = tells.send(written.map_err(|problem| problem.to_string()));
        is_written
    };
    // Puts down behind the last one what a tick has said.
    let notes = |slots: &mut Slots, many: u64, tick: &[u8]| match slots.notes(tick) {
        Ok(true) => stand.is(Some(many)),
        Ok(false) => {}
        // The next one holds what it has changed.
        Err(problem) => drop(tells(Err(problem))),
    };
    while let Some(next) = todo.next(|items| (items.pop_front(), 1)) {
        let is_last = todo.held().is_over;
        let is_written = match &next {
            None => true,
            Some((many, Item::Tick(tick))) => {
                notes(&mut slots, *many, tick);
                true
            }
            Some((many, Item::Snapshot(snapshot))) => {
                let mut last = *many;
                let mut said = |slots: &mut Slots| {
                    let (many, tick) = said_meanwhile(todo)?;
                    notes(slots, many, &tick);
                    last = many;
                    Some(tick)
                };
                let written = match snapshot {
                    Some(snapshot) => slots.takes(snapshot, &mut said),
                    None => slots.clear(),
                };
                stand.is(written.is_ok().then_some(last));
                tells(written)
            }
        };
        todo.change(|held| {
            held.at_work = None;
            let is_snapshot = |(_, item): &(u64, Item)| matches!(item, Item::Snapshot(_));
            if !is_written
                && !held.items.iter().any(is_snapshot)
                && let Some(next) = next
            {
                held.items.push_front(next);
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

/// What a tick has said while a snapshot is being written, up to the next one.
fn said_meanwhile(todo: &Todo<(u64, Item)>) -> Option<(u64, Vec<u8>)> {
    let items = &mut todo.held().items;
    match items.pop_front()? {
        (many, Item::Tick(tick)) => Some((many, tick)),
        next => {
            items.push_front(next);
            None
        }
    }
}

/// The files, as the thread has them that writes them.
struct Slots {
    folder: Place,
    before: Before,
    /// Those that are open.
    files: [Option<File>; SLOTS],
    /// Where the next tick comes in the last one, and how many stand there; none where something is missing.
    behind: Option<(u64, u64)>,
    /// The one that lies on the disk itself, and since when.
    synced: Option<usize>,
    synced_at: Instant,
    /// The one that a thread of its own is bringing there.
    syncing: Option<(usize, JoinHandle<io::Result<()>>)>,
    /// The last one of the run before, where this one can do nothing with it.
    to_set_aside: Option<usize>,
}

impl Slots {
    /// Writes it down, and behind it what the ticks say while that takes its time: `said` gives the next of it, which it has
    /// put down behind the one before.
    fn takes(
        &mut self,
        snapshot: &Snapshot,
        said: &mut dyn FnMut(&mut Slots) -> Option<Vec<u8>>,
    ) -> io::Result<()> {
        self.sets_aside()?;
        let last = self.before.last();
        let syncing = self.syncing.as_ref().map(|&(slot, _)| slot);
        let is_free = |&slot: &usize| ![last, self.synced, syncing].contains(&Some(slot));
        let slot = (0..SLOTS).find(is_free);
        let slot = slot.expect("three of four are not free at most");
        let number = last.and_then(|last| self.before.slots[last]);
        let head = Head::of(snapshot, number.map_or(0, |last| last.number + 1));
        // Until it is all there it is of no use.
        let was = self.before.slots[slot].take();
        let (mut file, was) = match self.files[slot].take() {
            Some(file) => (file, was),
            None => (opens(&place(&self.folder, slot))?, None),
        };
        file.seek(SeekFrom::Start(HEAD as u64))?;
        match was.is_some_and(|was| was.has_the_text_of(&head)) {
            true => drop(file.seek(SeekFrom::Current(snapshot.text.len() as i64))?),
            false => file.write_all(snapshot.text.as_bytes())?,
        }
        let mut meanwhile = Vec::new();
        for part in snapshot.state.chunks(AT_ONCE) {
            file.write_all(part)?;
            while let Some(tick) = said(self) {
                meanwhile.push(tick);
            }
        }
        let mut end = head.all();
        if was.is_none() || file.metadata()?.len() > FAR * end {
            file.set_len(end)?;
        }
        for (before, tick) in meanwhile.iter().enumerate() {
            let tick = framed(tick, head.number, before as u64);
            file.write_all(&tick)?;
            end += tick.len() as u64;
        }
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&head.bytes())?;
        self.files[slot] = Some(file);
        self.before.slots[slot] = Some(head);
        self.behind = Some((end, meanwhile.len() as u64));
        self.lets_sync()
    }

    /// Puts down behind the last one what a tick has said, if everything before it stands there. Says whether it does now.
    fn notes(&mut self, tick: &[u8]) -> io::Result<bool> {
        // Where it breaks off, none of those that follow would count.
        let Some((end, many)) = self.behind.take() else {
            return Ok(false);
        };
        let last = self.before.last();
        let last = last.and_then(|last| self.files[last].as_mut().zip(self.before.slots[last]));
        let Some((file, head)) = last else {
            return Ok(false);
        };
        let tick = framed(tick, head.number, many);
        file.seek(SeekFrom::Start(end))?;
        file.write_all(&tick)?;
        self.behind = Some((end + tick.len() as u64, many + 1));
        Ok(true)
    }

    /// Lets a thread of its own bring the last one onto the disk itself, if it is time for that: this one goes on meanwhile.
    fn lets_sync(&mut self) -> io::Result<()> {
        if self
            .syncing
            .as_ref()
            .is_some_and(|(_, of)| !of.is_finished())
        {
            return Ok(());
        }
        self.has_synced()?;
        if (self.synced.is_none() || self.synced_at.elapsed() >= SYNCS)
            && let Some(last) = self.before.last()
            && let Some(file) = &self.files[last]
        {
            let file = file.try_clone()?;
            self.syncing = Some((last, thread::spawn(move || file.sync_data())));
        }
        Ok(())
    }

    /// Waits until the thread is done that brings one there.
    fn has_synced(&mut self) -> io::Result<()> {
        if let Some((slot, thread)) = self.syncing.take() {
            let synced = thread.join();
            synced.map_err(|_| io::Error::other("the thread that syncs it has ended"))??;
            self.is_synced(slot);
        }
        Ok(())
    }

    fn is_synced(&mut self, slot: usize) {
        (self.synced, self.synced_at) = (Some(slot), Instant::now());
        // The others are opened anew, in case someone has cleared the folder.
        let last = self.before.last();
        for slot in (0..SLOTS).filter(|&slot| Some(slot) != last) {
            self.files[slot] = None;
        }
    }

    /// Brings the last one onto the disk itself, with what stands behind it.
    fn syncs(&mut self) -> io::Result<()> {
        self.has_synced()?;
        if let Some(last) = self.before.last()
            && let Some(file) = &self.files[last]
        {
            file.sync_data()?;
            self.is_synced(last);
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
        self.has_synced()?;
        (self.files, self.before, self.behind, self.synced) = Default::default();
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
            behind: None,
            synced_at: Instant::now(),
            syncing: None,
            to_set_aside: None,
        }
    }

    /// The `k`th of several that are as long as each other or not, of two versions of a program.
    fn snapshot(k: u8) -> Snapshot {
        Snapshot {
            text: Arc::from(if k % 5 < 3 { "(eins)" } else { "zwei" }),
            state: vec![k; 40 + usize::from(k % 3) * 9],
            journal: Vec::new(),
        }
    }

    /// What a tick says behind the `k`th.
    fn tick(k: u8, number: u8) -> Vec<u8> {
        vec![k ^ number; usize::from(k % 5) * 3 + usize::from(number)]
    }

    /// Nothing is said while it is being written.
    fn takes(slots: &mut Slots, snapshot: &Snapshot) {
        slots.takes(snapshot, &mut |_| None).unwrap();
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
        let mut last: Option<Snapshot> = None;
        // Wherever it breaks off while it writes one file, what stood there before is there, and the head of a file or of
        // what a tick says comes last.
        let breaks_off = |[was, is]: [&[Option<Vec<u8>>; SLOTS]; 2], last: Option<&Snapshot>| {
            let mut changed = (0..SLOTS).filter(|&slot| was[slot] != is[slot]);
            let slot = changed.next().unwrap();
            let new = is[slot].as_ref().unwrap();
            let old = was[slot].clone().unwrap_or_default();
            let is_same = |&at: &usize| old.get(at) == new.get(at);
            let begins = (HEAD..new.len()).take_while(is_same).count();
            for end in (HEAD + begins..=new.len()).step_by(3) {
                let mut half = old.clone();
                half.resize(old.len().max(end), 0);
                half[HEAD..end].copy_from_slice(&new[HEAD..end]);
                if half != *new {
                    fs::write(place(&folder, slot).whole(), half).unwrap();
                    assert_eq!(reads(&folder).0.and_then(Result::ok).as_ref(), last);
                }
            }
            fs::write(place(&folder, slot).whole(), new).unwrap();
            assert_eq!(changed.next(), None);
            slot
        };
        for k in 0..20 {
            if k % 7 == 6 {
                // Another run of the program.
                writes = slots(&folder);
            }
            // What two ticks say while the next one is being written stands behind the last one before that, if this run has
            // written it.
            let has_begun = writes.behind.is_some();
            let mut meanwhile = (0..k % 3).map(|number| tick(k, number));
            let mut was = bytes(&folder);
            let kept = [
                writes.synced,
                writes.syncing.as_ref().map(|&(slot, _)| slot),
            ];
            let mut said = |slots: &mut Slots| {
                let tick = meanwhile.next()?;
                assert_eq!(slots.notes(&tick).unwrap(), has_begun);
                if has_begun {
                    let last = last.as_mut().unwrap();
                    last.journal.push(tick.clone());
                    assert_eq!(reads(&folder).0, Some(Ok(last.clone())));
                    was = bytes(&folder);
                }
                Some(tick)
            };
            writes.takes(&snapshot(k), &mut said).unwrap();
            let mut now = snapshot(k);
            now.journal.extend((0..k % 3).map(|number| tick(k, number)));
            assert_eq!(reads(&folder).0, Some(Ok(now.clone())));
            let slot = breaks_off([&was, &bytes(&folder)], last.as_ref());
            assert!(!kept.contains(&Some(slot)));
            for number in k % 3..k % 5 {
                let was = bytes(&folder);
                assert!(writes.notes(&tick(k, number)).unwrap());
                breaks_off([&was, &bytes(&folder)], Some(&now));
                now.journal.push(tick(k, number));
                assert_eq!(reads(&folder).0, Some(Ok(now.clone())));
            }
            if k % 4 == 3 {
                writes.syncs().unwrap();
                assert_eq!(writes.synced, Some(slot));
            }
            last = Some(now);
        }
        // Whoever clears the folder while a program plays finds something there again.
        fs::remove_dir_all(folder.whole()).unwrap();
        for k in 20..23 {
            writes.syncs().unwrap();
            takes(&mut writes, &snapshot(k));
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
        takes(&mut slots(&folder), &snapshot(1));
        let path = place(&folder, 0).whole();
        let mut bytes = fs::read(&path).unwrap();
        bytes[MAGIC.len()] ^= 1;
        let its_sum = sum(&bytes[..HEAD - 8]);
        bytes[HEAD - 8..HEAD].copy_from_slice(&its_sum.to_le_bytes());
        fs::write(&path, &bytes).unwrap();
        let (left, before) = reads(&folder);
        assert!(left.unwrap().unwrap_err().contains("another engine") && before.is_any());
        takes(&mut slots(&folder), &snapshot(2));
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
            let mut keeper = Keeper::into(folder.clone(), before, is_of_use);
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
