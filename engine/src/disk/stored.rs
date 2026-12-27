//! What the `Stored` of a program hold (`65-stored`), in the data folder of its project: read once before the first tick,
//! and written beside the ticks whenever something was saved.

use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use super::watch::Place;
use super::writer::{Todo, writes_whole};
use crate::device::leaves_the_project;
use crate::kept::File;

/// How often at most a file is written where something is saved again and again, or where it cannot be written.
const PAUSE: Duration = Duration::from_secs(1);
/// How deep folders may lie in one another.
const DEEPEST: usize = 8;

/// All files that lie in this folder, each with its path in it, and what in it cannot be read.
pub(super) fn reads_all(folder: &Place) -> Vec<File> {
    let mut files = Vec::new();
    if folder.is_in_reach() {
        finds(folder, "", DEEPEST, &mut files);
    } else if folder.whole().exists() {
        let why = "a link leads out of the folder of the program".to_string();
        files.push(File::shut(String::new(), why));
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// Reads the files in the folder at this path, and those in its folders, but for what was not yet all there when a program
/// broke off.
fn finds(folder: &Place, path: &str, deep: usize, files: &mut Vec<File>) {
    let entries = folder.whole().join(path).read_dir();
    let entries = entries.and_then(|entries| entries.collect::<io::Result<Vec<_>>>());
    let entries = match entries {
        Ok(entries) => entries,
        Err(problem) => {
            let is_none = matches!(
                problem.kind(),
                ErrorKind::NotFound | ErrorKind::NotADirectory
            );
            if !is_none {
                files.push(File::shut(path.to_string(), problem.to_string()));
            }
            return;
        }
    };
    for entry in entries {
        // No program names a file whose name is no text.
        let (Ok(name), Ok(of)) = (entry.file_name().into_string(), entry.file_type()) else {
            continue;
        };
        let path = match path {
            "" => name,
            _ => format!("{path}/{name}"),
        };
        // A folder behind a link could lie in itself.
        let is_a_way = of.is_symlink() && entry.path().is_dir();
        if of.is_dir() && deep > 0 {
            finds(folder, &path, deep - 1, files);
        } else if is_a_way {
            files.push(File::shut(path, A_LINK.to_string()));
        } else if (of.is_file() || of.is_symlink()) && !is_a_part(&path) {
            files.extend(reads(folder, path));
        }
    }
}

const A_LINK: &str = "the engine keeps nothing behind a link to a folder";

/// Whether a file of this name is one that is not yet all there.
fn is_a_part(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.starts_with('.') && name.ends_with(".part")
}

/// The file at this path; none where it has just gone.
fn reads(folder: &Place, path: String) -> Option<File> {
    let place = folder.beside(format!("{}/{path}", folder.path));
    let text = match place.read() {
        Some(Ok(bytes)) => {
            String::from_utf8(bytes).map_err(|_| "it is no text in UTF-8".to_string())
        }
        Some(Err(problem)) => Err(problem),
        None if place.whole().symlink_metadata().is_err() => return None,
        None => Err("a link leads to nothing that can be read".to_string()),
    };
    Some(match text {
        Ok(text) => File::read(path, &text),
        Err(problem) => File::unreadable(path, problem),
    })
}

/// Why the next run would not find a file at this path.
fn is_out_of_sight(folder: &Place, path: &str) -> Option<&'static str> {
    let is_a_link = |end: usize| {
        let on_the_way = folder.whole().join(&path[..end]);
        on_the_way
            .symlink_metadata()
            .is_ok_and(|of| of.is_symlink())
    };
    let mut folders = path.match_indices('/').map(|(end, _)| end);
    if path.is_empty() {
        Some("this is no name of a file")
    } else if leaves_the_project(path) {
        Some("it leads out of the folder of what is stored")
    } else if is_a_part(path) {
        Some("a file is only called so until it is all there")
    } else if folders.clone().count() > DEEPEST {
        Some("more folders in one another than the engine looks into")
    } else {
        folders.any(is_a_link).then_some(A_LINK)
    }
}

/// Writes the files, one after the other, in a thread of its own.
pub(super) struct Keeper {
    todo: Arc<Todo<File>>,
    /// What became of each that was tried.
    tried: Receiver<(String, Result<(), String>)>,
    /// The files of which it was told that they cannot be written, and why.
    fails: BTreeMap<String, String>,
    /// Whether it was told that the disk does not answer.
    hangs: bool,
}

impl Keeper {
    pub(super) fn into(folder: Place) -> Keeper {
        let todo = Todo::new();
        let (tells, tried) = channel();
        let does = Arc::clone(&todo);
        std::thread::spawn(move || writes(&folder, &does, &tells));
        Keeper {
            todo,
            tried,
            fails: BTreeMap::new(),
            hangs: false,
        }
    }

    /// Each of these files is to stand there as it is now, whatever was still to be written of it.
    pub(super) fn takes(&self, files: Vec<File>) {
        self.todo.change(|held| {
            for file in files {
                held.items.retain(|before| before.path != file.path);
                held.items.push_back(file);
            }
        });
    }

    /// The files that cannot be written since the last time, each with the reason, or that can be again. The folder itself
    /// has no path.
    pub(super) fn changes(&mut self) -> Vec<(String, Result<(), String>)> {
        let mut changed = Vec::new();
        let hangs = self.todo.held().hangs();
        if hangs != std::mem::replace(&mut self.hangs, hangs) {
            let answers = match hangs {
                true => Err("the disk does not answer".to_string()),
                false => Ok(()),
            };
            changed.push((String::new(), answers));
        }
        for (path, result) in self.tried.try_iter() {
            let was = match &result {
                Ok(()) => self.fails.remove(&path),
                Err(reason) => self.fails.insert(path.clone(), reason.clone()),
            };
            if was != result.clone().err() {
                changed.push((path, result));
            }
        }
        changed
    }

    /// Nothing is saved any more. What cannot be written is tried once more.
    pub(super) fn ends(&self) {
        self.todo.ends(true);
    }

    /// The files in which the last does not stand, once all are tried or after this time.
    pub(super) fn left(&self, within: Duration) -> Vec<String> {
        let held = self.todo.waits(within, |held| held.is_done);
        held.items.iter().map(|file| file.path.clone()).collect()
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.ends();
    }
}

fn writes(folder: &Place, todo: &Todo<File>, tells: &Sender<(String, Result<(), String>)>) {
    // A file is one that is still to be written until it is.
    while let Some(files) = todo.next(|items| {
        let files: Vec<File> = items.iter().cloned().collect();
        let many = files.len();
        (files, many)
    }) {
        for file in &files {
            todo.change(|held| held.at_work = Some((Instant::now(), 1)));
            let result = write(folder, file);
            if result.is_ok() {
                // What came meanwhile is newer.
                todo.change(|held| held.items.retain(|left| !left.is(file)));
            }
            let _ = tells.send((file.path.clone(), result));
        }
        let is_over = todo.change(|held| {
            held.at_work = None;
            let was_tried = |left: &File| files.iter().any(|file| file.is(left));
            held.is_done = held.is_last && held.items.iter().all(was_tried);
            held.is_done
        });
        if is_over {
            return;
        }
        drop(todo.waits(PAUSE, |held| held.is_over));
    }
}

/// Puts this file in the place of the one that is there.
fn write(folder: &Place, file: &File) -> Result<(), String> {
    if let Some(why) = is_out_of_sight(folder, &file.path) {
        return Err(why.to_string());
    }
    let place = folder.beside(format!("{}/{}", folder.path, file.path));
    let written = writes_whole(&place, file.text()?.as_bytes());
    written.map_err(|problem| problem.to_string())
}
