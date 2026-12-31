//! What a program writes into files while it plays (FILE-82, FILE-83, FILE-86, FILE-88 to FILE-97). Each device
//! that writes has a thread of its own, so that a slow disk holds up nothing else.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use super::watch::Place;
use crate::Value;
use crate::civil::WallClock;
use crate::content::log::{Before, Log};
use crate::content::text_of;
use crate::device::{leaves_the_project, plain};
use crate::picture::Picture;
use crate::zone::Zone;

/// How many lines are held while the file cannot be written (FILE-86).
const LINES: usize = 10_000;
/// How long lines gather before they are written together: a line stands in the file within a second (FILE-83).
const GATHERS: Duration = Duration::from_millis(250);
/// How long it is until the next attempt to write.
const AGAIN: Duration = Duration::from_secs(1);
/// How long a disk may take to write before it counts as one that cannot be written.
const HANGS: Duration = Duration::from_secs(2);
/// How large all that waits to be written into a folder may be, in bytes: some fifteen pictures of 1920 to 1080 texels,
/// each as the engine has it, or very many texts.
const WAITS: usize = 1 << 29;

/// What is still to do, for a thread that does it.
#[derive(Debug)]
pub(super) struct Todo<T> {
    held: Mutex<Held<T>>,
    has_changed: Condvar,
}

#[derive(Debug)]
pub(super) struct Held<T> {
    pub(super) items: VecDeque<T>,
    /// What the thread is at: since when, and how many of what it is to do.
    pub(super) at_work: Option<(Instant, usize)>,
    /// It could not be done, and so the thread tries it again, also where nothing more is to do.
    tries_again: bool,
    /// Nothing comes any more: the thread ends once all is done.
    pub(super) is_over: bool,
    /// It ends also where something cannot be done, once it has tried it again.
    pub(super) is_last: bool,
    /// The thread has ended.
    pub(super) is_done: bool,
}

impl<T> Held<T> {
    /// Whether the thread is at something for so long that the disk does not seem to answer.
    pub(super) fn hangs(&self) -> bool {
        self.at_work
            .is_some_and(|(since, _)| since.elapsed() > HANGS)
    }
}

impl<T> Todo<T> {
    pub(super) fn new() -> Arc<Todo<T>> {
        Arc::new(Todo {
            held: Mutex::new(Held {
                items: VecDeque::new(),
                at_work: None,
                tries_again: false,
                is_over: false,
                is_last: false,
                is_done: false,
            }),
            has_changed: Condvar::new(),
        })
    }

    pub(super) fn held(&self) -> MutexGuard<'_, Held<T>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn change<R>(&self, change: impl FnOnce(&mut Held<T>) -> R) -> R {
        let result = change(&mut self.held());
        self.has_changed.notify_all();
        result
    }

    /// Something more is to do, unless the thread has ended.
    pub(super) fn adds(&self, item: T) -> bool {
        self.change(|held| {
            if !held.is_done {
                held.is_over = false;
                held.items.push_back(item);
            }
            !held.is_done
        })
    }

    /// Takes what is to be done next, once there is something or it is to be tried again, and says how many that are;
    /// none where nothing comes any more, and with that the thread ends.
    pub(super) fn next<R>(&self, takes: impl FnOnce(&mut VecDeque<T>) -> (R, usize)) -> Option<R> {
        let is_idle =
            |held: &mut Held<T>| held.items.is_empty() && !held.is_over && !held.tries_again;
        let held = self.has_changed.wait_while(self.held(), is_idle);
        let mut held = held.unwrap_or_else(PoisonError::into_inner);
        if held.items.is_empty() && held.is_over {
            held.is_done = true;
            drop(held);
            self.has_changed.notify_all();
            return None;
        }
        held.tries_again = false;
        let (next, many) = takes(&mut held.items);
        held.at_work = Some((Instant::now(), many));
        Some(next)
    }

    /// Waits so long, or until this holds.
    pub(super) fn waits(
        &self,
        long: Duration,
        until: impl Fn(&Held<T>) -> bool,
    ) -> MutexGuard<'_, Held<T>> {
        let goes_on = |held: &mut Held<T>| !until(held);
        let held = self
            .has_changed
            .wait_timeout_while(self.held(), long, goes_on);
        held.unwrap_or_else(PoisonError::into_inner).0
    }

    /// More may come than was said, unless the thread has ended.
    fn goes_on(&self) -> bool {
        self.change(|held| {
            held.is_over &= held.is_done;
            !held.is_done
        })
    }

    /// Nothing comes any more. What cannot be done is tried again and again, or for the last time.
    pub(super) fn ends(&self, is_last: bool) {
        self.change(|held| {
            held.is_over = true;
            held.is_last |= is_last;
        });
    }
}

/// What the thread of a log has to do.
#[derive(Clone, Debug)]
enum Step {
    /// From now on it writes such lines, below this head.
    Begins(Log, String),
    /// This was sent then.
    Line(When, Value),
}

/// When a line was sent.
#[derive(Clone, Debug)]
pub(super) enum When {
    /// The wall clock of the program showed this (FILE-78).
    Shown(WallClock),
    /// The program was told none, so it is that of the computer.
    At(SystemTime),
}

/// The file of a `CsvLog`.
#[derive(Debug)]
pub(super) struct Lines {
    todo: Arc<Todo<Step>>,
    file: Arc<Mutex<Health>>,
}

/// How it is with the file of a log.
#[derive(Debug, Default)]
struct Health {
    /// What came of the last attempt to write, or why there was nothing to write into.
    last: Option<Result<(), String>>,
    /// How many lines are lost as more waited than are held.
    lost: usize,
}

impl Health {
    fn of(of: &Mutex<Health>) -> MutexGuard<'_, Health> {
        of.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Lines {
    pub(super) fn into(place: Place, log: Log, head: String) -> Lines {
        let lines = Lines {
            todo: Todo::new(),
            file: Arc::default(),
        };
        lines.goes_on_as(log, head);
        let (todo, file) = (Arc::clone(&lines.todo), Arc::clone(&lines.file));
        std::thread::spawn(move || writes_lines(&place, &todo, &file));
        lines
    }

    /// The lines to come are those of this log, unless all is written and nothing was to come any more.
    pub(super) fn goes_on_as(&self, log: Log, head: String) -> bool {
        self.todo.adds(Step::Begins(log, head))
    }

    /// This was sent then.
    pub(super) fn takes(&self, at: When, message: Value) {
        let cannot_write = matches!(Health::of(&self.file).last, Some(Err(_)));
        let lost = self.todo.change(|held| {
            held.items.push_back(Step::Line(at, message));
            // Twice as many, so that it does not count them all at each line.
            let are_many = held.items.len() >= 2 * LINES;
            match are_many && (cannot_write || held.hangs()) {
                true => keeps_the_last(&mut held.items),
                false => 0,
            }
        });
        Health::of(&self.file).lost += lost;
    }

    /// That the host can write, or why it cannot; none before it has tried.
    pub(super) fn state(&self) -> Option<Result<(), String>> {
        match self.todo.held().hangs() {
            true => Some(Err("the disk does not answer".to_string())),
            false => Health::of(&self.file).last.clone(),
        }
    }

    /// How many lines were lost since the last time as more waited than are held.
    pub(super) fn lost(&self) -> usize {
        std::mem::take(&mut Health::of(&self.file).lost)
    }

    /// No line comes any more. Those that still wait are written as soon as the host can, or it tries that only once
    /// more, where the run is over.
    pub(super) fn ends(&self, is_last: bool) {
        self.todo.ends(is_last);
    }

    /// Whether nothing comes any more and all lines are written.
    pub(super) fn is_done(&self) -> bool {
        self.todo.held().is_done
    }

    /// How many lines do not stand in the file, once nothing more is written into it, or as far as anyone knows after
    /// this time.
    pub(super) fn left(&self, within: Duration) -> usize {
        let mut held = self.todo.waits(within, |held| held.is_done);
        let lost = keeps_the_last(&mut held.items);
        let at_work = held.at_work.map_or(0, |(_, many)| many);
        self.lost() + lost + at_work + lines_in(&held.items)
    }
}

impl Drop for Lines {
    fn drop(&mut self) {
        self.todo.ends(true);
    }
}

fn lines_in<'s>(steps: impl IntoIterator<Item = &'s Step>) -> usize {
    let is_a_line = |step: &&Step| matches!(step, Step::Line(..));
    steps.into_iter().filter(is_a_line).count()
}

/// Of more lines than are held the oldest go (FILE-86); gives how many that are.
fn keeps_the_last(steps: &mut VecDeque<Step>) -> usize {
    let lost = lines_in(&*steps).saturating_sub(LINES);
    let mut left = lost;
    steps.retain(|step| {
        let goes = left > 0 && matches!(step, Step::Line(..));
        left -= usize::from(goes);
        !goes
    });
    lost
}

/// Writes what there is to do until nothing comes any more.
fn writes_lines(place: &Place, todo: &Todo<Step>, file: &Mutex<Health>) {
    let mut writing: Option<Writing<'_>> = None;
    let zone = Arc::new(Zone::of_the_computer());
    let mut can_write = true;
    while let Some((steps, lost)) = todo.next(|items| {
        let lost = if can_write { 0 } else { keeps_the_last(items) };
        // What belongs to another head is for later.
        let begins = |step: &Step| matches!(step, Step::Begins(..));
        let end = items.iter().skip(1).position(begins);
        let end = end.map_or(items.len(), |end| end + 1);
        let steps: Vec<Step> = items.drain(..end).collect();
        let lines = lines_in(&steps);
        ((steps, lost), lines)
    }) {
        Health::of(file).lost += lost;
        if let Some(Step::Begins(log, head)) = steps.first() {
            // As long as nothing was written, it is the first time.
            let is_first = writing.as_ref().is_none_or(|last| last.makes_its_folder);
            writing = Some(Writing::of(place, *log, head, is_first));
        }
        let writing = writing.as_mut().expect("it begins with one");
        let log = writing.log;
        let lines = steps.iter().filter_map(|step| match step {
            Step::Line(when, message) => {
                let clock = match when {
                    When::Shown(clock) => clock,
                    When::At(moment) => &WallClock::at(*moment, &zone),
                };
                log.line(clock, message)
            }
            Step::Begins(..) => None,
        });
        let result = writing.writes(&lines.collect::<String>());
        can_write = result.is_ok();
        Health::of(file).last = Some(result.map_err(|problem| problem.to_string()));
        let (is_over, lost) = todo.change(|held| {
            held.at_work = None;
            held.tries_again = !can_write;
            if can_write {
                return (false, 0);
            }
            let is_line = |step: &Step| matches!(step, Step::Line(..));
            let lines = steps.into_iter().filter(is_line);
            lines.rev().for_each(|line| held.items.push_front(line));
            (held.is_last, keeps_the_last(&mut held.items))
        });
        Health::of(file).lost += lost;
        if is_over {
            todo.change(|held| held.is_done = true);
            return;
        }
        drop(match can_write {
            // Behind another head no more lines gather for this one.
            true => todo.waits(GATHERS, |held| {
                held.is_over || matches!(held.items.front(), Some(Step::Begins(..)))
            }),
            false => todo.waits(AGAIN, |held| held.is_last),
        });
    }
}

/// A file in which a log goes on.
struct Writing<'p> {
    place: &'p Place,
    path: PathBuf,
    log: Log,
    head: String,
    /// How long the file was when this host wrote into it last; none before.
    length: Option<u64>,
    /// Whether the folder of the file is made where it is missing: only at first, as a disk that was pulled out
    /// takes its folder with it.
    makes_its_folder: bool,
}

impl<'p> Writing<'p> {
    fn of(place: &'p Place, log: Log, head: &str, makes_its_folder: bool) -> Writing<'p> {
        Writing {
            place,
            path: place.whole(),
            log,
            head: head.to_string(),
            length: None,
            makes_its_folder,
        }
    }

    /// Writes these lines behind what stands in the file, all of them or none.
    fn writes(&mut self, lines: &str) -> io::Result<()> {
        let length = match self.path.metadata() {
            Ok(of) => Some(of.len()),
            Err(problem) if problem.kind() == ErrorKind::NotFound => None,
            Err(problem) => return Err(problem),
        };
        let mut text = String::new();
        // Someone else has changed it, or it is the first time.
        if length.is_none() || length != self.length {
            text = self.begins()?;
        }
        text += lines;
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)?;
        let before = file.metadata()?.len();
        let written = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_data());
        if let Err(problem) = written {
            // No half of a line stays.
            let _ = file.set_len(before);
            return Err(problem);
        }
        self.length = Some(before + text.len() as u64);
        self.makes_its_folder = false;
        Ok(())
    }

    /// What is to stand before the first line. A file of another table goes out of the way.
    fn begins(&mut self) -> io::Result<String> {
        self.place.is_no_other()?;
        let there = match fs::read(&self.path) {
            Ok(bytes) => text_of(&bytes),
            Err(problem) if problem.kind() == ErrorKind::NotFound => {
                if let Some(folder) = self.path.parent().filter(|_| self.makes_its_folder) {
                    fs::create_dir_all(folder)?;
                }
                String::new()
            }
            Err(problem) => return Err(problem),
        };
        Ok(match self.log.before(&self.head, &there) {
            Before::Lines { is_ended: true } => String::new(),
            Before::Lines { is_ended: false } => "\n".to_string(),
            Before::Nothing => self.head.clone(),
            Before::Another => {
                fs::rename(&self.path, free_name(&self.path))?;
                self.head.clone()
            }
        })
    }
}

/// The first of `name-1.csv`, `name-2.csv` and so on that is not there (FILE-82).
fn free_name(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let (stem, ending) = match name.rfind('.') {
        Some(point) => name.split_at(point),
        None => (&*name, ""),
    };
    let mut names = (1..).map(|k| path.with_file_name(format!("{stem}-{k}{ending}")));
    let is_free = |path: &PathBuf| fs::symlink_metadata(path).is_err();
    names
        .find(is_free)
        .expect("there are more names than files")
}

/// A file that is written as a whole: where, and what.
struct Whole {
    place: Place,
    /// What the program calls it.
    name: String,
    content: Content,
}

/// What is to stand in a file.
pub(super) enum Content {
    Bytes(Vec<u8>),
    /// A text or a picture that the program gives.
    Value(Value),
}

/// Files that are written as a whole, one after the other: those of a `Folder`, and what is kept of the files that
/// a program reads.
pub(super) struct Files {
    todo: Arc<Todo<Whole>>,
    /// How large what waits is.
    load: Arc<AtomicUsize>,
    /// What became of each, by its name.
    written: Receiver<(String, Result<(), String>)>,
}

impl Files {
    pub(super) fn new() -> Files {
        let (todo, load) = (Todo::new(), Arc::default());
        let (tells, written) = channel();
        let (does, less) = (Arc::clone(&todo), Arc::clone(&load));
        std::thread::spawn(move || writes_files(&does, &less, &tells));
        Files {
            todo,
            load,
            written,
        }
    }

    /// Writes this into a file of this folder, or says at once why it does not (FILE-91, FILE-94).
    pub(super) fn takes(&self, folder: &Place, name: &str, of: Content) -> Result<(), String> {
        let last = name.rsplit(['/', '\\']).next();
        if leaves_the_project(name) {
            return Err("the name leads out of the folder".to_string());
        }
        if matches!(last, None | Some("" | ".")) {
            return Err("the name is none of a file".to_string());
        }
        if matches!(&of, Content::Value(value) if !matches!(value, Value::String(_)))
            && !name.ends_with(".png")
        {
            return Err("the name of a picture ends with .png".to_string());
        }
        let size = of.size();
        let before = self.load.fetch_add(size, Ordering::Relaxed);
        if before > 0 && before + size > WAITS {
            self.load.fetch_sub(size, Ordering::Relaxed);
            return Err("too much before it is not written yet".to_string());
        }
        let place = folder.beside(format!("{}/{}", folder.path, plain(name)));
        self.todo.adds(Whole {
            place,
            name: name.to_string(),
            content: of,
        });
        Ok(())
    }

    /// What has become of the files since the last time.
    pub(super) fn written(&self) -> impl Iterator<Item = (String, Result<(), String>)> {
        self.written.try_iter()
    }

    /// More files may come than was said, unless all are written.
    pub(super) fn goes_on(&self) -> bool {
        self.todo.goes_on()
    }

    /// Whether nothing comes any more and all files are written, as far as they can be.
    pub(super) fn is_done(&self) -> bool {
        self.todo.held().is_done
    }

    /// No file comes any more; those that wait are written.
    pub(super) fn ends(&self) {
        self.todo.ends(false);
    }

    /// How many files are not written yet, once all are or after this time.
    pub(super) fn left(&self, within: Duration) -> usize {
        let held = self.todo.waits(within, |held| held.is_done);
        held.items.len() + held.at_work.map_or(0, |(_, many)| many)
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        self.todo.ends(true);
    }
}

fn writes_files(
    todo: &Todo<Whole>,
    load: &AtomicUsize,
    tells: &Sender<(String, Result<(), String>)>,
) {
    let next = |items: &mut VecDeque<Whole>| (items.pop_front().expect("there is one"), 1);
    while let Some(Whole {
        place,
        name,
        content,
    }) = todo.next(next)
    {
        let size = content.size();
        let result = content.bytes().and_then(|bytes| {
            let written = writes_whole(&place, &bytes);
            written.map_err(|problem| problem.to_string())
        });
        load.fetch_sub(size, Ordering::Relaxed);
        // Also where no one asks any more, all of them are written.
        let _ = tells.send((name, result));
        todo.change(|held| held.at_work = None);
    }
}

impl Content {
    /// About how much memory it needs.
    fn size(&self) -> usize {
        match self {
            Content::Bytes(bytes) => bytes.len(),
            Content::Value(Value::String(text)) => text.len(),
            // Four numbers for each texel.
            Content::Value(Value::Raster { size, .. }) => {
                let sides = size.iter().map(|&side| side as usize);
                sides.fold(16, usize::saturating_mul)
            }
            Content::Value(_) => 0,
        }
    }

    fn bytes(self) -> Result<Vec<u8>, String> {
        match self {
            Content::Bytes(bytes) => Ok(bytes),
            Content::Value(Value::String(text)) => Ok(text.into_bytes()),
            Content::Value(picture) => Picture::of(&picture).map(|picture| picture.png()),
        }
    }
}

/// Puts a file with this in it in the place of the one that is there, which stays until the new one is all there
/// (FILE-90).
pub(super) fn writes_whole(place: &Place, bytes: &[u8]) -> io::Result<()> {
    place.is_no_other()?;
    let path = &place.whole();
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let part = path.with_file_name(format!(".{name}.{}.part", std::process::id()));
    let written = File::create(&part)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&part, path));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: Log = Log {
        separator: ',',
        has_time: false,
    };

    /// A new place for one test.
    fn place(name: &str) -> Place {
        let name = format!("fugator-{}-writes-{name}", std::process::id());
        Place {
            folder: std::env::temp_dir().join(name),
            path: "log/p.csv".to_string(),
            is_confined: false,
        }
    }

    /// Sends so many numbers, one after the other.
    fn sends(lines: &Lines, numbers: std::ops::Range<usize>) {
        for k in numbers {
            let fields = vec![("n".to_string(), Value::Int(k as i32))];
            let name = "Zahl".to_string();
            lines.takes(When::At(SystemTime::now()), Value::Record { name, fields });
        }
    }

    /// The file with these numbers in it.
    fn holds(numbers: std::ops::Range<usize>) -> String {
        "n\n".to_string() + &numbers.map(|k| format!("{k}\n")).collect::<String>()
    }

    const LONG: Duration = Duration::from_secs(60);

    /// FILE-83: where the host can write no line is lost, however many come at once.
    #[test]
    fn all_lines_are_written() {
        let place = place("all");
        let lines = Lines::into(place.clone(), LOG, "n\n".to_string());
        sends(&lines, 0..5 * LINES);
        lines.ends(true);
        assert_eq!(lines.left(LONG), 0);
        assert_eq!(lines.state(), Some(Ok(())));
        assert!(fs::read_to_string(place.whole()).unwrap() == holds(0..5 * LINES));
        fs::remove_dir_all(place.folder).unwrap();
    }

    /// FILE-86: while it cannot write, the host holds the last lines, also behind another head; those before them are
    /// counted.
    #[test]
    fn the_last_lines_are_written_once_it_can() {
        let place = place("last");
        let in_the_way = place.whole();
        fs::create_dir_all(&in_the_way).unwrap();
        let lines = Lines::into(place.clone(), LOG, "m\n".to_string());
        waits_for(&lines, false);
        sends(&lines, 0..LINES);
        assert!(lines.goes_on_as(LOG, "n\n".to_string()));
        sends(&lines, LINES..3 * LINES + 5);
        lines.ends(false);
        assert!(!lines.is_done());
        fs::remove_dir(&in_the_way).unwrap();
        assert_eq!(lines.left(LONG), 2 * LINES + 5);
        let written = fs::read_to_string(&in_the_way).unwrap();
        assert!(written == holds(2 * LINES + 5..3 * LINES + 5));
        // The run was not over, but nothing was to come any more.
        assert!(lines.is_done() && !lines.goes_on_as(LOG, "n\n".to_string()));
        fs::remove_dir_all(place.folder).unwrap();
    }

    /// Waits until the log can write or cannot.
    fn waits_for(lines: &Lines, can_write: bool) {
        let begun = Instant::now();
        while lines.state().map(|state| state.is_ok()) != Some(can_write) {
            assert!(begun.elapsed() < LONG);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// FILE-86: a log that nothing was sent to hears, too, that it can write again, also behind another head and where
    /// its folder is still to be made.
    #[test]
    fn a_log_without_lines_comes_back() {
        for has_another in [false, true] {
            let place = place(&format!("quiet-{has_another}"));
            fs::create_dir(&place.folder).unwrap();
            let in_the_way = place.folder.join("log");
            fs::write(&in_the_way, "").unwrap();
            let lines = Lines::into(place.clone(), LOG, "m\n".to_string());
            waits_for(&lines, false);
            if has_another {
                lines.goes_on_as(LOG, "n\n".to_string());
                std::thread::sleep(AGAIN + GATHERS);
            }
            fs::remove_file(in_the_way).unwrap();
            waits_for(&lines, true);
            let head = if has_another { "n\n" } else { "m\n" };
            assert_eq!(fs::read_to_string(place.whole()).unwrap(), head);
            fs::remove_dir_all(place.folder).unwrap();
        }
    }

    /// FILE-83: many heads one after the other keep no line waiting.
    #[test]
    fn another_head_waits_for_no_lines() {
        const HEADS: usize = 40;
        let place = place("heads");
        let begun = Instant::now();
        let lines = Lines::into(place.clone(), LOG, "n\n".to_string());
        for k in 0..HEADS {
            sends(&lines, k..k + 1);
            lines.goes_on_as(LOG, format!("n{k}\n"));
        }
        waits_for(&lines, true);
        let last = place.whole().with_file_name(format!("p-{HEADS}.csv"));
        while !last.exists() {
            assert!(begun.elapsed() < GATHERS * HEADS as u32);
            std::thread::sleep(Duration::from_millis(5));
        }
        // The last head still gets its file, so the folder goes only once that is written.
        lines.ends(true);
        assert_eq!(lines.left(LONG), 0);
        assert_eq!(
            fs::read_to_string(place.whole()).unwrap(),
            format!("n{}\n", HEADS - 1)
        );
        fs::remove_dir_all(place.folder).unwrap();
    }

    /// FILE-86: at the end of the run it is tried once more, and then the lines are counted that no file has.
    #[test]
    fn the_end_waits_for_no_disk() {
        let place = place("end");
        fs::create_dir_all(place.whole()).unwrap();
        let lines = Lines::into(place.clone(), LOG, "n\n".to_string());
        sends(&lines, 0..7);
        lines.goes_on_as(LOG, "m\n".to_string());
        sends(&lines, 7..9);
        lines.ends(true);
        assert_eq!(lines.left(LONG), 9);
        assert!(lines.is_done());
        fs::remove_dir_all(place.folder).unwrap();
    }

    /// FILE-86: of more lines than are held the oldest go, whatever stands between them.
    #[test]
    fn the_last_lines_are_held() {
        let line = |k: usize| match k % 1000 {
            0 => Step::Begins(LOG, k.to_string()),
            _ => Step::Line(When::At(SystemTime::now()), Value::Int(k as i32)),
        };
        let mut steps: VecDeque<Step> = (0..LINES + 5000).map(line).collect();
        let heads = |steps: &VecDeque<Step>| steps.len() - lines_in(steps);
        let before = heads(&steps);
        let lines = lines_in(&steps);
        assert_eq!(keeps_the_last(&mut steps), lines - LINES);
        assert_eq!((lines_in(&steps), heads(&steps)), (LINES, before));
        let last = LINES as i32 + 4999;
        assert!(matches!(steps.back(), Some(Step::Line(_, Value::Int(k))) if *k == last));
        steps.truncate(LINES);
        let held = steps.len();
        assert_eq!(keeps_the_last(&mut steps), 0);
        assert_eq!(steps.len(), held);
    }

    #[test]
    fn a_free_name_keeps_the_ending() {
        let folder = std::env::temp_dir().join(format!("fugator-{}-names", std::process::id()));
        fs::create_dir(&folder).unwrap();
        for (name, free) in [
            ("a.b.csv", "a.b-1.csv"),
            ("a.b.csv", "a.b-2.csv"),
            ("log", "log-1"),
        ] {
            let path = free_name(&folder.join(name));
            assert_eq!(path, folder.join(free));
            fs::write(path, "").unwrap();
        }
        fs::remove_dir_all(folder).unwrap();
    }

    /// More may come after all as long as not everything is done: then what comes is done, too.
    #[test]
    fn more_can_come_until_all_is_done() {
        let todo = Todo::new();
        let next = || {
            let next = todo.next(|items| (items.pop_front(), 1));
            todo.change(|held| held.at_work = None);
            next.flatten()
        };
        assert!(todo.adds(1));
        todo.ends(false);
        assert!(todo.goes_on(), "it still has something to do");
        assert_eq!(next(), Some(1));
        // Were it over now, it would wait for nothing and be done.
        assert!(!todo.held().is_over);
        assert!(todo.adds(2));
        assert_eq!(next(), Some(2));
        todo.ends(false);
        assert_eq!(next(), None);
        assert!(!todo.goes_on() && !todo.adds(3));
        assert!(todo.held().is_over && todo.held().items.is_empty());
    }

    /// The files of a folder that comes again go on after those before it, unless all of them are written.
    #[test]
    fn files_go_on_until_all_are_written() {
        let files = Files::new();
        assert!(!files.is_done() && files.goes_on());
        let place = place("files");
        let bytes = || Content::Bytes(b"1".to_vec());
        files.takes(&place, "a", bytes()).unwrap();
        files.ends();
        assert_eq!(files.left(LONG), 0);
        assert!(files.is_done() && !files.goes_on());
        assert!(place.whole().join("a").exists());
        fs::remove_dir_all(place.folder).unwrap();
    }

    /// Whoever writes ends once nobody is left who could give it something, and what waits is written before that.
    #[test]
    fn a_thread_ends_with_whoever_gives_it_something() {
        fn ends<T>(todo: &std::sync::Weak<T>) {
            let begun = Instant::now();
            while todo.strong_count() > 0 {
                assert!(begun.elapsed() < LONG, "the thread goes on");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let place = place("dropped");
        let lines = Lines::into(place.clone(), LOG, "n\n".to_string());
        sends(&lines, 0..3);
        let todo = Arc::downgrade(&lines.todo);
        drop(lines);
        ends(&todo);
        assert_eq!(fs::read_to_string(place.whole()).unwrap(), holds(0..3));
        let files = Files::new();
        let folder = place.beside("folder".to_string());
        let of = Content::Bytes(b"1".to_vec());
        files.takes(&folder, "a", of).unwrap();
        let todo = Arc::downgrade(&files.todo);
        drop(files);
        ends(&todo);
        assert!(folder.whole().join("a").exists());
        fs::remove_dir_all(place.folder).unwrap();
    }
}
