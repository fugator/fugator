//! What the `Stored` of a program hold (`65-stored`), in the data folder of its project: read once before the first tick,
//! and written beside the ticks whenever something was saved.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, ErrorKind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use super::watch::Place;
use super::writer::{Todo, writes_whole};
use crate::device::{leaves_the_project, plain};
use crate::kept::File;

/// How often at most a file is written where something is saved again and again, or where it cannot be written.
const PAUSE: Duration = Duration::from_secs(1);
/// How deep folders may lie in one another.
const DEEPEST: usize = 8;

/// All files that lie in this folder, each with its path in it.
pub(super) fn reads_all(folder: &Place) -> Vec<File> {
    let mut paths = Vec::new();
    if folder.is_in_reach() {
        finds(folder, "", DEEPEST, &mut paths);
    }
    paths.sort();
    let files = paths.into_iter().filter_map(|path| {
        let text = folder.beside(format!("{}/{path}", folder.path)).read()?;
        let text = text.and_then(|bytes| {
            String::from_utf8(bytes).map_err(|_| "it is no text in UTF-8".to_string())
        });
        Some(match text {
            Ok(text) => File::read(path, &text),
            Err(problem) => File::unreadable(path, problem),
        })
    });
    files.collect()
}

/// Finds the files behind this path, and those in its folders, but for what was not yet all there when a program broke
/// off.
fn finds(folder: &Place, behind: &str, deep: usize, paths: &mut Vec<String>) {
    let Ok(entries) = folder.whole().join(behind).read_dir() else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let path = format!("{behind}{name}");
        // A link to a folder is none, so that there is an end.
        let is_a_folder = entry.file_type().is_ok_and(|of| of.is_dir());
        let is_a_part = name.starts_with('.') && name.ends_with(".part");
        match is_a_folder {
            true if deep > 0 => finds(folder, &format!("{path}/"), deep - 1, paths),
            false if !is_a_part => paths.push(path),
            _ => {}
        }
    }
}

/// Writes the files, one after the other, in a thread of its own.
pub(super) struct Keeper {
    todo: Arc<Todo<File>>,
    /// What became of each that was tried.
    tried: Receiver<(String, Result<(), String>)>,
    /// Whether it was told that a file cannot be written.
    fails: BTreeMap<String, String>,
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
        }
    }

    pub(super) fn takes(&self, files: Vec<File>) {
        for file in files {
            self.todo.adds(file);
        }
    }

    /// The files that cannot be written since the last time, each with the reason, or that can be again.
    pub(super) fn changes(&mut self) -> Vec<(String, Result<(), String>)> {
        let mut changed = Vec::new();
        let answers = match self.todo.held().hangs() {
            true => Err("the disk does not answer".to_string()),
            false => Ok(()),
        };
        // The folder itself has no path.
        let folder = std::iter::once((String::new(), answers));
        for (path, result) in folder.chain(self.tried.try_iter()) {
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
        let mut left: Vec<String> = held.items.iter().map(|file| file.path.clone()).collect();
        left.dedup();
        left
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.ends();
    }
}

fn writes(folder: &Place, todo: &Todo<File>, tells: &Sender<(String, Result<(), String>)>) {
    // How each file was written last.
    let mut last: HashMap<String, File> = HashMap::new();
    while let Some(files) = todo.next(|items| {
        let mut files: Vec<File> = Vec::new();
        for file in items.drain(..) {
            // Of each only what is to stand there in the end.
            files.retain(|before| before.path != file.path);
            files.push(file);
        }
        let many = files.len();
        (files, many)
    }) {
        let mut left = Vec::new();
        for file in files {
            if last
                .get(&file.path)
                .is_some_and(|last| last.holds_the_same(&file))
            {
                continue;
            }
            let result = write(folder, &file);
            let _ = tells.send((file.path.clone(), result.clone()));
            match result {
                Ok(()) => drop(last.insert(file.path.clone(), file)),
                Err(_) => left.push(file),
            }
        }
        let is_over = todo.change(|held| {
            held.at_work = None;
            for file in left.into_iter().rev() {
                // What came meanwhile is newer.
                if held.items.iter().all(|new| new.path != file.path) {
                    held.items.push_front(file);
                    held.is_done = held.is_last;
                }
            }
            held.is_done
        });
        if is_over {
            return;
        }
        drop(todo.waits(PAUSE, |held| held.is_over));
    }
}

/// Puts this file in the place of the one that is there, or takes that away where nothing is left in it.
fn write(folder: &Place, file: &File) -> Result<(), String> {
    if leaves_the_project(&file.path) {
        return Err("it leads out of the folder of what is stored".to_string());
    }
    let place = folder.beside(format!("{}/{}", folder.path, plain(&file.path)));
    let gone = |result: io::Result<()>| match result {
        Err(problem) if problem.kind() != ErrorKind::NotFound => Err(problem),
        _ => Ok(()),
    };
    let written = match file.text() {
        Some(text) => writes_whole(&place, text?.as_bytes()),
        None => gone(fs::remove_file(place.whole())),
    };
    written.map_err(|problem| problem.to_string())
}
