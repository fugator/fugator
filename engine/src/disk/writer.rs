//! What a program writes into files while it plays (FILE-82, FILE-83, FILE-86, FILE-88 to FILE-97). Each device
//! that writes has a thread of its own, so that a slow disk holds up nothing else.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use crate::Value;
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
/// How many files wait to be written into a folder at most.
const FILES: usize = 100;

/// What is still to do, for a thread that does it.
#[derive(Debug)]
struct Todo<T> {
    held: Mutex<Held<T>>,
    is_there_more: Condvar,
}

#[derive(Debug)]
struct Held<T> {
    items: VecDeque<T>,
    /// Nothing comes any more.
    is_over: bool,
}

impl<T> Todo<T> {
    fn new() -> Arc<Todo<T>> {
        Arc::new(Todo {
            held: Mutex::new(Held {
                items: VecDeque::new(),
                is_over: false,
            }),
            is_there_more: Condvar::new(),
        })
    }

    fn held(&self) -> MutexGuard<'_, Held<T>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change<R>(&self, change: impl FnOnce(&mut Held<T>) -> R) -> R {
        let result = change(&mut self.held());
        self.is_there_more.notify_all();
        result
    }

    /// Waits until there is something, or nothing comes any more.
    fn waits(&self) -> MutexGuard<'_, Held<T>> {
        let is_idle = |held: &mut Held<T>| held.items.is_empty() && !held.is_over;
        let held = self.is_there_more.wait_while(self.held(), is_idle);
        held.unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits so long, but no longer than until nothing comes any more.
    fn rests(&self, long: Duration) {
        let goes_on = |held: &mut Held<T>| !held.is_over;
        let held = self
            .is_there_more
            .wait_timeout_while(self.held(), long, goes_on);
        drop(held);
    }
}

/// What the thread of a log has to do.
#[derive(Clone, Debug)]
enum Step {
    /// From now on it writes such lines, below this head.
    Begins(Log, String),
    /// This was sent at this time.
    Line(SystemTime, Value),
}

/// The file of a `CsvLog`.
#[derive(Debug)]
pub(super) struct Lines {
    todo: Arc<Todo<Step>>,
    /// That the host can write, or why it cannot: once in the beginning, and whenever that is no longer as before.
    states: Receiver<Result<(), String>>,
    /// How many lines are left at the end that could not be written.
    ended: Receiver<usize>,
}

impl Lines {
    pub(super) fn into(path: PathBuf, log: Log, head: String) -> Lines {
        let todo = Todo::new();
        let (tells, states) = channel();
        let (ends, ended) = channel();
        let of = Arc::clone(&todo);
        std::thread::spawn(move || {
            let left = writes_lines(&path, &of, &tells);
            let _ = ends.send(left);
        });
        let lines = Lines {
            todo,
            states,
            ended,
        };
        lines.goes_on_as(log, head);
        lines
    }

    /// The lines to come are those of this log.
    pub(super) fn goes_on_as(&self, log: Log, head: String) {
        self.todo
            .change(|held| held.items.push_back(Step::Begins(log, head)));
    }

    /// This was sent at this time.
    pub(super) fn takes(&self, at: SystemTime, message: Value) {
        self.todo.change(|held| {
            held.items.push_back(Step::Line(at, message));
            keeps_the_last(&mut held.items);
        });
    }

    /// How it is with the file, if that has changed.
    pub(super) fn state(&self) -> Option<Result<(), String>> {
        self.states.try_iter().last()
    }

    /// No line comes any more.
    pub(super) fn ends(&self) {
        self.todo.change(|held| held.is_over = true);
    }

    /// How many lines could not be written, once all are, or as far as anyone knows after this time; none where all
    /// stand in the file.
    pub(super) fn left(&self, within: Duration) -> Option<usize> {
        let left = self.ended.recv_timeout(within);
        let left = left.unwrap_or_else(|_| lines_in(&self.todo.held().items));
        (left > 0).then_some(left)
    }
}

fn lines_in(steps: &VecDeque<Step>) -> usize {
    let is_a_line = |step: &&Step| matches!(step, Step::Line(..));
    steps.iter().filter(is_a_line).count()
}

/// Of more lines than are held the oldest go (FILE-86).
fn keeps_the_last(steps: &mut VecDeque<Step>) {
    // As many steps are no lines only after as many swaps.
    if steps.len() <= LINES {
        return;
    }
    while lines_in(steps) > LINES {
        let oldest = steps.iter().position(|step| matches!(step, Step::Line(..)));
        steps.remove(oldest.expect("there are some"));
    }
}

/// Writes what there is to do until nothing comes any more, and gives how many lines it could not write.
fn writes_lines(path: &Path, todo: &Todo<Step>, tells: &Sender<Result<(), String>>) -> usize {
    let mut writing: Option<Writing<'_>> = None;
    let mut could_write = None;
    let mut zone = Zone::of_the_computer();
    loop {
        let (steps, is_over) = {
            let mut held = todo.waits();
            // What belongs to another head is for later.
            let begins = |step: &Step| matches!(step, Step::Begins(..));
            let end = held.items.iter().skip(1).position(begins);
            let end = end.map_or(held.items.len(), |end| end + 1);
            let steps: Vec<Step> = held.items.drain(..end).collect();
            (steps, held.is_over && held.items.is_empty())
        };
        if let Some(Step::Begins(log, head)) = steps.first() {
            writing = Some(Writing::of(path, *log, head, writing.is_none()));
            could_write = None;
        }
        // It begins with one, and nothing is left where nothing comes any more.
        let Some(writing) = writing.as_mut().filter(|_| !steps.is_empty()) else {
            return 0;
        };
        let log = writing.log;
        let lines = steps.iter().filter_map(|step| match step {
            Step::Line(at, message) => log.line(log.has_time.then(|| zone.text(*at)), message),
            Step::Begins(..) => None,
        });
        let result = writing.writes(&lines.collect::<String>());
        let can_write = result.is_ok();
        if could_write.replace(can_write) != Some(can_write) {
            let _ = tells.send(result.map_err(|problem| problem.to_string()));
        }
        if !can_write {
            let left = todo.change(|held| {
                let is_line = |step: &Step| matches!(step, Step::Line(..));
                let lines = steps.into_iter().filter(is_line);
                lines.rev().for_each(|line| held.items.push_front(line));
                keeps_the_last(&mut held.items);
                lines_in(&held.items)
            });
            if is_over {
                return left;
            }
        }
        todo.rests(if can_write { GATHERS } else { AGAIN });
    }
}

/// A file in which a log goes on.
struct Writing<'p> {
    path: &'p Path,
    log: Log,
    head: String,
    /// How long the file was when this host wrote into it last; none before.
    length: Option<u64>,
    /// Whether the folder of the file is made where it is missing: only at first, as a disk that was pulled out
    /// takes its folder with it.
    makes_its_folder: bool,
}

impl<'p> Writing<'p> {
    fn of(path: &'p Path, log: Log, head: &str, makes_its_folder: bool) -> Writing<'p> {
        Writing {
            path,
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
            .open(self.path)?;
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
        let there = match fs::read(self.path) {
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
                fs::rename(self.path, free_name(self.path))?;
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
    path: PathBuf,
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
    /// What became of each, by its name.
    written: Receiver<(String, Result<(), String>)>,
    ended: Receiver<()>,
}

impl Files {
    pub(super) fn new() -> Files {
        let todo = Todo::new();
        let (tells, written) = channel();
        let (ends, ended) = channel();
        let of = Arc::clone(&todo);
        std::thread::spawn(move || {
            writes_files(&of, &tells);
            let _ = ends.send(());
        });
        Files {
            todo,
            written,
            ended,
        }
    }

    /// Writes this into a file of this folder, or says at once why it does not (FILE-91, FILE-94).
    pub(super) fn takes(&self, folder: &Path, name: &str, of: Content) -> Result<(), String> {
        let plain = plain(name);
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
        let whole = Whole {
            path: folder.join(plain),
            name: name.to_string(),
            content: of,
        };
        self.todo.change(|held| match held.items.len() < FILES {
            true => {
                held.items.push_back(whole);
                Ok(())
            }
            false => Err("too many files before it are not written yet".to_string()),
        })
    }

    /// What has become of the files since the last time.
    pub(super) fn written(&self) -> impl Iterator<Item = (String, Result<(), String>)> {
        self.written.try_iter()
    }

    pub(super) fn ends(&self) {
        self.todo.change(|held| held.is_over = true);
    }

    /// Whether all files are written, once they are or after this time.
    pub(super) fn are_written(&self, within: Duration) -> bool {
        self.ended.recv_timeout(within).is_ok()
    }
}

fn writes_files(todo: &Todo<Whole>, tells: &Sender<(String, Result<(), String>)>) {
    loop {
        let Some(whole) = todo.waits().items.pop_front() else {
            return;
        };
        let result = whole.content.bytes().and_then(|bytes| {
            let written = writes_whole(&whole.path, &bytes);
            written.map_err(|problem| problem.to_string())
        });
        // Also where no one asks any more, all of them are written.
        let _ = tells.send((whole.name, result));
    }
}

impl Content {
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
fn writes_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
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

    /// FILE-86: of more lines than are held the oldest go, whatever stands between them.
    #[test]
    fn the_last_lines_are_held() {
        let log = Log {
            separator: ',',
            has_time: false,
        };
        let line = |k: usize| match k % 1000 {
            0 => Step::Begins(log, k.to_string()),
            _ => Step::Line(SystemTime::now(), Value::Int(k as i32)),
        };
        let mut steps: VecDeque<Step> = (0..LINES + 5000).map(line).collect();
        let heads = |steps: &VecDeque<Step>| steps.len() - lines_in(steps);
        let before = heads(&steps);
        keeps_the_last(&mut steps);
        assert_eq!((lines_in(&steps), heads(&steps)), (LINES, before));
        let last = LINES as i32 + 4999;
        assert!(matches!(steps.back(), Some(Step::Line(_, Value::Int(k))) if *k == last));
        steps.truncate(LINES);
        let held = steps.len();
        keeps_the_last(&mut steps);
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
}
