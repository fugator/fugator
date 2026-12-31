//! What the commands read from files and write into them: a program with its modules, and a recording.

use std::collections::VecDeque;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{PoisonError, RwLock};
use std::time::{Duration, SystemTime};

use crate::block;
use crate::command::{Changed, Told};
use crate::edit::Splice;
use crate::module;
use crate::play::{recorded, recorded_with, script_line, swap_line};
use crate::project::{File, Project, Shelved, replaced};

/// The folders beside Fugator whose modules every show finds, the first before the second: one's own, and those that come
/// with Fugator, which a new version replaces.
pub const SHELVES: [&str; 2] = ["my-nodes", "nodes"];

/// Where the modules lie that every show finds: beside the program that runs, or beside its folder where only there is
/// one of these folders, as the commands have a folder of their own. They need not be there.
pub fn shelves() -> Vec<PathBuf> {
    let itself = std::env::current_exe();
    itself.map_or(Vec::new(), |of| shelves_beside(&of))
}

/// The [`shelves`] of a program in this file.
pub fn shelves_beside(program: &Path) -> Vec<PathBuf> {
    let folders = || program.ancestors().skip(1).take(2);
    let has_one = |folder: &&Path| SHELVES.iter().any(|name| folder.join(name).is_dir());
    let folder = folders().find(has_one).or(folders().next());
    let folder = folder.unwrap_or(Path::new(""));
    SHELVES.map(|name| folder.join(name)).to_vec()
}

/// Where the program itself comes from.
#[derive(Clone, Debug)]
pub enum Root {
    Path(PathBuf),
    /// It is there already, under this name.
    Text(File),
}

/// The program with the modules it reaches, which lie in these files, and in the files `*.fuga` of these folders but for
/// its `record`, or else on the [`shelves`]. What an answer calls a file leaves out the folder `within`, and that is the
/// folder of a program that comes from no file. The error says which file cannot be read, or why they make no program.
pub fn gathered(
    root: Root,
    others: &[PathBuf],
    record: Option<&Path>,
    within: Option<&Path>,
) -> Result<Project, String> {
    gathered_with(root, others, &shelves(), record, within)
}

/// The program as [`gathered`] reads it, with these folders as its shelves ([`Project::with_shelves`]). One that is not
/// there or cannot be read holds nothing.
pub fn gathered_with(
    root: Root,
    others: &[PathBuf],
    shelves: &[PathBuf],
    record: Option<&Path>,
    within: Option<&Path>,
) -> Result<Project, String> {
    let (paths, named) = (files_of(others, record)?, others.to_vec());
    // Each file once, whichever way it was named.
    let mut seen = Vec::new();
    let mut is_new = |path: &Path| {
        // What is no file, such as a pipe, has no such path.
        let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let new = !seen.contains(&real);
        seen.push(real);
        new
    };
    let (program, folder) = match root {
        Root::Path(path) => {
            is_new(&path);
            let folder = path.parent().unwrap_or(Path::new(""));
            (file(&path, within)?, Some(folder.to_path_buf()))
        }
        Root::Text(file) => (file, within.map(Path::to_path_buf)),
    };
    let mut others = Vec::new();
    for path in paths {
        if is_new(&path) {
            others.push(file(&path, within)?);
        }
    }
    let on_shelves = on_shelves(shelves, record, within, is_new);
    let project = Project::with_shelves(program, others, on_shelves)?;
    let project = project.among(Around {
        others: named,
        shelves: shelves.to_vec(),
        record: record.map(Path::to_path_buf),
        within: within.map(Path::to_path_buf),
    });
    Ok(match folder {
        Some(folder) => project.in_folder(&folder),
        None => project,
    })
}

/// The files that lie on each of these shelves, as far as they are new.
fn on_shelves(
    shelves: &[PathBuf],
    record: Option<&Path>,
    within: Option<&Path>,
    mut is_new: impl FnMut(&Path) -> bool,
) -> Vec<Vec<Shelved>> {
    let shelves = shelves.iter().filter(|of| of.is_dir());
    let shelves = shelves.map(|shelf| {
        let files = files_of(std::slice::from_ref(shelf), record).unwrap_or_default();
        let files = files.into_iter().filter(|path| is_new(path));
        files.map(|path| on_a_shelf(&path, within)).collect()
    });
    shelves.collect()
}

/// Where the modules of a program were looked for: these files and folders, and these shelves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Around {
    others: Vec<PathBuf>,
    shelves: Vec<PathBuf>,
    record: Option<PathBuf>,
    within: Option<PathBuf>,
}

/// The modules that a `use` would bring to a program and that it does not have, each in its file as that stands now. One
/// that cannot be read is none of them.
pub fn beside(project: &Project) -> Vec<File> {
    let Some(of) = project.around() else {
        return Vec::new();
    };
    let (record, within) = (of.record.as_deref(), of.within.as_deref());
    let mut seen = Vec::new();
    let mut is_new = |path: &Path| {
        let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let new = !seen.contains(&real);
        seen.push(real);
        new
    };
    let others = files_of(&of.others, record).unwrap_or_default();
    let others = others.iter().filter(|path| path.is_file() && is_new(path));
    let others = others.filter_map(|path| file(path, within).ok()).collect();
    project.usable(others, on_shelves(&of.shelves, record, within, is_new))
}

/// These files, and in the place of each folder its files that hold Fuga; the recording of the program is
/// none of its modules, and neither are those with a number behind its name, as [`Record::unused`] gives
/// them.
pub fn files_of(paths: &[PathBuf], record: Option<&Path>) -> Result<Vec<PathBuf>, String> {
    // It is not there before the first tick.
    let there = record.and_then(|path| path.canonicalize().ok());
    let is_record = |path: &PathBuf| {
        let Some(record) = record else {
            return false;
        };
        let folder = |path: &Path| path.parent().map(Path::to_path_buf);
        let folder = |path: &Path| folder(path).and_then(|of| of.join(".").canonicalize().ok());
        (there.is_some() && path.canonicalize().ok() == there)
            || (is_numbered(path, record) && folder(path) == folder(record))
    };
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            let programs = programs_in(path).map_err(|e| told(path, &e))?;
            files.extend(programs.into_iter().filter(|path| !is_record(path)));
        } else {
            files.push(path.clone());
        }
    }
    Ok(files)
}

/// A name as the part in front of its ending, and the ending with its point.
fn split(path: &Path) -> (String, String) {
    let part = |of: Option<&std::ffi::OsStr>| of.map(|of| of.to_string_lossy().into_owned());
    let ending = part(path.extension()).map(|of| format!(".{of}"));
    let stem = part(path.file_stem());
    (stem.unwrap_or_default(), ending.unwrap_or_default())
}

/// Whether the name of a file is that of this one with a number behind it, such as `evening-2.fuga`.
fn is_numbered(path: &Path, of: &Path) -> bool {
    let ((name, ending), (stem, its)) = (split(path), split(of));
    let number = name
        .strip_prefix(&stem)
        .and_then(|rest| rest.strip_prefix('-'));
    ending == its && number.is_some_and(|number| number.parse::<u64>().is_ok())
}

/// The files of a folder that hold Fuga, in the order of their names; a hidden one is none.
fn programs_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = entries.collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.ends_with(".fuga") && !name.starts_with('.') && path.is_file()
    });
    paths.sort();
    Ok(paths)
}

fn file(path: &Path, within: Option<&Path>) -> Result<File, String> {
    let of = shelved(path, within);
    of.problem.map_or(Ok(of.file), Err)
}

/// Why a file is no text of Fuga.
const NO_TEXT: &str = "stream did not contain valid UTF-8";

/// A file with what can be read of it, and why that is not all of it.
fn shelved(path: &Path, within: Option<&Path>) -> Shelved {
    let name = within.and_then(|within| path.strip_prefix(within).ok());
    let name = name.unwrap_or(path);
    // It is read once, as what is no file, such as a pipe, gives its text only once.
    let read = std::fs::read(path).map(String::from_utf8);
    let (text, problem) = match read {
        Ok(Ok(text)) => (text, None),
        Ok(Err(e)) => {
            // The name of a module is to be read also where a letter beside it is not, or where each has two bytes.
            let text = String::from_utf8_lossy(e.as_bytes()).replace('\0', "");
            let problem = io::Error::new(io::ErrorKind::InvalidData, NO_TEXT);
            (text, Some(told(name, &problem)))
        }
        Err(e) => (String::new(), Some(told(name, &e))),
    };
    let name = name.display().to_string();
    Shelved {
        file: File { name, text },
        problem,
    }
}

/// A file on a shelf. One that an editor has saved with two bytes for each letter can be read, but as nothing one can use.
fn on_a_shelf(path: &Path, within: Option<&Path>) -> Shelved {
    let mut of = shelved(path, within);
    if of.problem.is_none() && of.file.text.contains('\0') {
        of.file.text = of.file.text.replace('\0', "");
        of.problem = Some(format!("{}: {NO_TEXT}", of.file.name));
    }
    of
}

/// A program in files that can change while it plays. It is looked at again and again, as no file says by
/// itself that it has changed.
#[derive(Debug)]
pub struct Watched {
    program: PathBuf,
    others: Vec<PathBuf>,
    shelves: Vec<PathBuf>,
    record: Option<PathBuf>,
    /// How the files were at the last look.
    looks: Vec<Look>,
    /// How many looks to come still read them, although they look the same: a file can change twice
    /// within what a clock tells apart.
    settles: u32,
    /// The files of the last program that had modules in files, each with the name of its module, and for how many looks
    /// one of them is gone or empty.
    reached: Vec<(PathBuf, String)>,
    lacks: u32,
    /// What was read last, or why it could not be.
    last: Result<Project, String>,
}

/// The files of a program behind its first, each with the name of the module in it.
fn modules_of(project: &Project) -> impl Iterator<Item = (PathBuf, String)> {
    let files = project.files().skip(1);
    files.filter_map(|of| {
        Some((
            PathBuf::from(&of.name),
            module::in_a_file(&of.text)?.named.name?,
        ))
    })
}

/// How a file looks from outside: its path, its length and when it was written, as far as it is there.
type Look = (PathBuf, Option<(u64, Option<SystemTime>)>);

impl Watched {
    /// How long it is best to wait between two looks. A file that is written stands still for so long when it
    /// is there to its end; one that is written more slowly can be read before.
    pub const PAUSE: Duration = Duration::from_millis(50);
    /// How many looks behind a change read the files.
    const SETTLES: u32 = 40;
    /// For how many looks it waits for a file that is gone or empty. Whoever saves a file may take it away or empty it
    /// before, and until it is there again no other module of its name may come instead.
    const LACKS: u32 = 20;

    /// The program as [`gathered`] reads it from these files and folders, as it performs
    /// ([`Project::performing`]), and what looks at them from then on; its `record` is none of them.
    pub fn gathered(
        program: &Path,
        others: &[PathBuf],
        record: Option<&Path>,
    ) -> Result<(Project, Watched), String> {
        Watched::gathered_with(program, others, &shelves(), record)
    }

    /// The program as [`gathered_with`] reads it, and what looks at its files.
    pub fn gathered_with(
        program: &Path,
        others: &[PathBuf],
        shelves: &[PathBuf],
        record: Option<&Path>,
    ) -> Result<(Project, Watched), String> {
        let mut watched = Watched {
            program: program.to_path_buf(),
            others: others.to_vec(),
            shelves: shelves.to_vec(),
            record: record.map(Path::to_path_buf),
            looks: Vec::new(),
            settles: Watched::SETTLES,
            reached: Vec::new(),
            lacks: 0,
            last: Err(String::new()),
        };
        // Before they are read, so that a change behind that is seen.
        watched.looks = watched.looks();
        let project = watched.read()?;
        watched.reaches(&project);
        watched.last = Ok(project.clone());
        Ok((project, watched))
    }

    fn read(&self) -> Result<Project, String> {
        let _together = TOGETHER.read().unwrap_or_else(PoisonError::into_inner);
        let root = Root::Path(self.program.clone());
        let record = self.record.as_deref();
        let project = gathered_with(root, &self.others, &self.shelves, record, None);
        project.map(Project::performing)
    }

    /// Remembers the files of this program. One without any may be broken, so it keeps those of the last one.
    fn reaches(&mut self, project: &Project) {
        let of: Vec<_> = modules_of(project).collect();
        if !of.is_empty() {
            self.reached = of;
        }
    }

    /// The modules of the last program whose files are there and have nothing in them, or cannot be read.
    fn hollow(&self) -> Vec<(PathBuf, String)> {
        let is_hollow = |(path, _): &&(PathBuf, String)| {
            let text = std::fs::read(path).unwrap_or_default();
            path.is_file() && text.trim_ascii().is_empty()
        };
        self.reached.iter().filter(is_hollow).cloned().collect()
    }

    fn looks(&self) -> Vec<Look> {
        let look = |path: PathBuf| {
            let of = std::fs::metadata(&path).ok();
            (path, of.map(|of| (of.len(), of.modified().ok())))
        };
        // A folder that cannot be read has none.
        let shelves = self.shelves.iter().filter(|path| path.is_dir());
        let files = self.others.iter().chain(shelves).flat_map(|path| {
            let path = std::slice::from_ref(path);
            files_of(path, self.record.as_deref()).unwrap_or_default()
        });
        let files = [self.program.clone()].into_iter().chain(files);
        files.map(look).collect()
    }

    /// Whether everything it was named is a file or a folder. What is not, such as a pipe, can be read
    /// only once.
    pub fn can_change(&self) -> bool {
        let mut paths = self.others.iter().chain([&self.program]);
        paths.all(|path| path.is_file() || path.is_dir())
    }

    /// Looks at the files, and gives the program if it is another one than at the last time, or says why
    /// there is none any more. As long as a file looks another way each time it gives nothing.
    pub fn look(&mut self) -> Option<Result<Project, String>> {
        if self.has_changed() {
            return None;
        }
        self.settles = self.settles.checked_sub(1)?;
        let hollow = self.hollow();
        let is_whole = hollow.is_empty() && self.reached.iter().all(|of| of.0.is_file());
        self.lacks = if is_whole { 0 } else { self.lacks + 1 };
        if (1..Watched::LACKS).contains(&self.lacks) {
            return None;
        }
        let read = self.read();
        // A module may come from another file, but not as its own has nothing in it.
        let read = read.and_then(|project| {
            let names: Vec<String> = modules_of(&project).map(|(_, name)| name).collect();
            let instead = hollow.iter().find(|(_, name)| names.contains(name));
            match instead {
                Some((path, _)) => Err(format!("{}: {NOTHING_IN_IT}", path.display())),
                None => Ok(project),
            }
        });
        if read == self.last || self.has_changed() {
            return None;
        }
        self.last.clone_from(&read);
        if let Ok(project) = &read {
            self.reaches(project);
        }
        // Whoever writes a file often empties it first.
        let is_empty = |project: &Project| project.program().text.trim().is_empty();
        Some(match read {
            Ok(project) if is_empty(&project) => {
                Err(format!("{}: {NOTHING_IN_IT}", self.program.display()))
            }
            read => read,
        })
    }

    /// Sends the program again whenever one of its files has changed, as long as someone hears it; with
    /// `confirm` what it has no place for may get lost. Where the performance is recorded, a program that no
    /// recording can hold comes as the reason.
    pub fn tells(mut self, changes: Sender<Changed>, confirm: bool) {
        if !self.can_change() {
            return;
        }
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Watched::PAUSE);
                let Some(mut project) = self.look() else {
                    continue;
                };
                if self.record.is_some() {
                    project = project.and_then(|of| as_recorded(&of).map(|_| of));
                }
                let changed = Changed::Version { project, confirm };
                if changes.send(changed).is_err() {
                    return;
                }
            }
        });
    }

    /// Whether the files look another way than at the last look.
    fn has_changed(&mut self) -> bool {
        let looks = self.looks();
        let has_changed = looks != self.looks;
        if has_changed {
            (self.looks, self.settles) = (looks, Watched::SETTLES);
        }
        has_changed
    }
}

/// Why a file that has become empty is no other version.
pub const NOTHING_IN_IT: &str = "there is nothing in it";

/// A problem with a file, as one line.
pub fn told(path: &Path, problem: &io::Error) -> String {
    format!("{}: {problem}", path.display())
}

/// Writes a gesture into a file: these pieces are replaced in the text that the graph shows of it. It gives what stood in
/// the file and what stands there now. Where the file holds another text by now, it stays as it is, and the error says so.
pub fn rewrite(path: &Path, shown: &str, splices: &[Splice]) -> Result<(String, String), String> {
    let before = std::fs::read_to_string(path).map_err(|e| told(path, &e))?;
    let after = if before == shown {
        replaced(&before, splices)
    } else if block::undivided(&before) == shown {
        // Of a module in a file of its own the graph shows a line that would divide a block with another sign.
        let own = splices.iter().map(|of| Splice {
            range: of.range.clone(),
            text: block::divided(&of.text, &before),
        });
        replaced(&before, &own.collect::<Vec<_>>())
    } else {
        return Err(format!("{}: {ANOTHER_TEXT}", path.display()));
    };
    writes_whole(path, &after).map_err(|e| told(path, &e))?;
    Ok((before, after))
}

/// What stands in the file that has this text in a program: the same, unless a line of it would divide a block, which stands
/// in the program with another sign. Where the file holds another text by now, or none, it is the text of the program.
pub(crate) fn as_it_stands(path: &Path, shown: &str) -> String {
    let text = text_of(path).ok();
    let text = text.filter(|text| block::undivided(text) == shown);
    text.unwrap_or_else(|| shown.to_string())
}

/// What stands in a file. Nothing else is read, such as a pipe, of which nobody knows when it ends.
pub(crate) fn text_of(path: &Path) -> io::Result<String> {
    is_a_file(path)?;
    std::fs::read_to_string(path)
}

pub(crate) fn bytes_of(path: &Path) -> io::Result<Vec<u8>> {
    is_a_file(path)?;
    std::fs::read(path)
}

fn is_a_file(path: &Path) -> io::Result<()> {
    match std::fs::metadata(path)?.is_file() {
        true => Ok(()),
        false => Err(io::Error::new(io::ErrorKind::InvalidInput, "it is no file")),
    }
}

/// Puts a text back into a file where one stands that a gesture made of it.
pub fn put_back(path: &Path, from: &str, to: &str) -> Result<(), String> {
    let now = std::fs::read_to_string(path).map_err(|e| told(path, &e))?;
    if now != from {
        return Err(format!("{}: {ANOTHER_TEXT}", path.display()));
    }
    writes_whole(path, to).map_err(|e| told(path, &e))
}

/// Whoever writes several files at once has this alone, so that nobody here reads a program with half of them.
static TOGETHER: RwLock<()> = RwLock::new(());

/// A file with the text that stands in it, and the one that is to stand there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    pub path: PathBuf,
    pub from: String,
    pub to: String,
}

/// Writes into several files at once, each of which still holds the text that it is said to hold. A program that is
/// [`Watched`] here has all of them or none. Where one cannot be written, all stay as they are, and the error says why.
pub fn put_all_back(files: &[Rewritten]) -> Result<(), String> {
    put_together(&[], files)
}

/// The same with files that are not there yet, each with its text, in folders that need not be there either.
pub(crate) fn put_together(new: &[(PathBuf, String)], files: &[Rewritten]) -> Result<(), String> {
    let _together = TOGETHER.write().unwrap_or_else(PoisonError::into_inner);
    for (k, (path, text)) in new.iter().enumerate() {
        let written = match path.exists() {
            true => Err(format!("{}: {ANOTHER_TEXT}", path.display())),
            false => writes_new(path, text),
        };
        if written.is_err() {
            takes_away(&new[..k]);
            return written;
        }
    }
    let written = put_each_back(files);
    if written.is_err() {
        takes_away(new);
    }
    written
}

fn takes_away(new: &[(PathBuf, String)]) {
    for (path, _) in new {
        let _ = std::fs::remove_file(path);
    }
}

/// Writes a file that is not there yet, with the folders on the way to it.
pub(crate) fn writes_new(path: &Path, text: impl AsRef<[u8]>) -> Result<(), String> {
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    let written = folder.and_then(|()| writes_whole(path, text));
    written.map_err(|e| told(path, &e))
}

fn put_each_back(files: &[Rewritten]) -> Result<(), String> {
    for (k, of) in files.iter().enumerate() {
        let Err(mut problems) = put_back(&of.path, &of.from, &of.to) else {
            continue;
        };
        for before in files[..k].iter().rev() {
            if let Err(problem) = put_back(&before.path, &before.to, &before.from) {
                problems += "; ";
                problems += &problem;
            }
        }
        return Err(problems);
    }
    Ok(())
}

/// Why a gesture is not written into a file.
pub const ANOTHER_TEXT: &str = "the file holds another text by now, so this is not written into it";

/// Puts a file with this text in the place of the one that is there, which stays until the new one is all there; a link to
/// one stays a link, and one that nobody may write stays as it is. That it has come to the disk is not waited for: a
/// picture would come too late for it.
pub(crate) fn writes_whole(file: &Path, text: impl AsRef<[u8]>) -> io::Result<()> {
    let real = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    let permissions = std::fs::metadata(&real).ok().map(|of| of.permissions());
    if permissions.as_ref().is_some_and(|of| of.readonly()) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let name = real.file_name().unwrap_or_default().to_string_lossy();
    let part = real.with_file_name(format!(".{name}.{}.part", std::process::id()));
    let written = std::fs::write(&part, text);
    let written = written.and_then(|()| match permissions {
        Some(of) => std::fs::set_permissions(&part, of),
        None => Ok(()),
    });
    let written = written.and_then(|()| std::fs::rename(&part, &real));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

/// A recording on its way into a file.
#[derive(Debug)]
pub struct Record {
    to: PathBuf,
    /// What it begins with.
    program: String,
    /// The file, once something has come of the performance, and how much of it is whole lines.
    file: Option<(std::fs::File, u64)>,
    /// Where the lines of a tick of `show` begin in it, for each of the last ones that has any since the last version came:
    /// how long a tick of an island has computed is told behind them. And the last of those that are not here any more.
    begins: VecDeque<(u64, u64)>,
    before: Option<u64>,
    /// The number of the last tick, counted from 1.
    ticks: usize,
    /// Whether it has ended, as the file took no more.
    is_over: bool,
}

impl Record {
    /// A recording of this program into a file that is not there yet.
    pub fn of(project: &Project, to: &Path) -> Result<Record, String> {
        let program = as_recorded(project)?;
        if to.exists() {
            return Err(format!("{}: there is a file already", to.display()));
        }
        Ok(Record {
            to: to.to_path_buf(),
            program,
            file: None,
            begins: VecDeque::new(),
            before: None,
            ticks: 0,
            is_over: false,
        })
    }

    /// Where a recording goes that is meant for this file: there, or once a recording is there, to the next
    /// file with a number behind its name.
    pub fn unused(to: &Path) -> PathBuf {
        let (stem, ending) = split(to);
        let numbered = (2_u64..).map(|k| to.with_file_name(format!("{stem}-{k}{ending}")));
        let mut files = [to.to_path_buf()].into_iter().chain(numbered);
        let unused = files.find(|file| !file.exists());
        unused.expect("there are more numbers than files")
    }

    /// Where it goes.
    pub fn to(&self) -> &Path {
        &self.to
    }

    /// Whether it has ended before the performance, as the file took no more.
    pub fn is_over(&self) -> bool {
        self.is_over
    }

    /// Writes down what is told, as far as it belongs in a recording: the program, in a file that was
    /// not there before, and each line that was taken and each version that came after the first, at
    /// once, so that all of them are there however the performance ends. A program that gives no tick
    /// leaves no file.
    ///
    /// Where the file takes no more, as the disk is full, the recording ends with the last line that is whole, once and
    /// for all, and this gives what there is to tell of it: with a hole in it `run` would give another evening. It fails
    /// only where there is no file to begin with.
    pub fn hear(&mut self, of: &Told) -> Result<Option<Told>, String> {
        if self.is_over {
            return Ok(None);
        }
        if let Told::Swapped {
            from: 1, project, ..
        } = of
        {
            // The program does not begin: this one does.
            self.program = as_recorded(project)?;
            return Ok(None);
        }
        if let Told::Found { line, .. } = of {
            // It is there before the program gives something.
            if let Some((module, line)) = line {
                self.program = recorded_with(&self.program, *module, line);
            }
            return Ok(None);
        }
        let after = match of {
            // Without it that tick has taken no time, and nothing behind its begin is certain.
            Told::Lasted { after, .. } => *after,
            _ => self.ticks,
        };
        if let Told::Tick { number, .. } = of {
            self.ticks = *number;
        }
        let Some(behind) = behind(of) else {
            return Ok(None);
        };
        let (file, whole) = match &mut self.file {
            Some(file) => file,
            none => {
                let mut new = std::fs::OpenOptions::new();
                let file = new.read(true).write(true).create_new(true).open(&self.to);
                none.insert((file.map_err(|e| told(&self.to, &e))?, 0))
            }
        };
        let begins = if *whole == 0 { &self.program } else { "" };
        let written = behind.and_then(|behind| {
            file.write_all(begins.as_bytes())?;
            *whole += begins.len() as u64;
            let at = match of {
                Told::Took { at, .. } | Told::Heard { at, .. } | Told::Lasted { at, .. } => *at,
                Told::Swapped { .. } => {
                    (self.begins, self.before) = (VecDeque::new(), None);
                    file.write_all(behind.as_bytes())?;
                    *whole += behind.len() as u64;
                    return Ok(());
                }
                _ => return Ok(()),
            };
            // The lines of a script stand in the order of their ticks.
            let later = self.begins.partition_point(|of| of.0 <= at);
            let Some(&(_, place)) = self.begins.get(later) else {
                if self.begins.back().is_none_or(|last| last.0 < at) {
                    self.begins.push_back((at, *whole));
                }
                while self.begins.front().is_some_and(|of| of.0 + LASTS < at) {
                    self.before = self.begins.pop_front().map(|of| of.0);
                }
                file.write_all(behind.as_bytes())?;
                *whole += behind.len() as u64;
                return Ok(());
            };
            if later == 0 && self.before.is_some_and(|before| before > at) {
                return Err(io::Error::other(LASTED));
            }
            let mut all = behind.into_bytes();
            let more = all.len() as u64;
            file.seek(SeekFrom::Start(place))?;
            file.read_to_end(&mut all)?;
            file.seek(SeekFrom::Start(place))?;
            let was = std::mem::replace(whole, place);
            file.write_all(&all)?;
            *whole = was + more;
            for of in self.begins.range_mut(later..) {
                of.1 += more;
            }
            if later == 0 || self.begins[later - 1].0 < at {
                self.begins.insert(later, (at, place));
            }
            Ok(())
        });
        let Err(problem) = written else {
            return Ok(None);
        };
        // Should not even that be done, half a line stays at its end, and `run` may take another number from it.
        let _ = match *whole {
            0 => std::fs::remove_file(&self.to),
            whole => file.set_len(whole),
        };
        self.is_over = true;
        Ok(Some(Told::Lost {
            name: self.to.display().to_string(),
            after,
            reason: problem.to_string(),
        }))
    }
}

/// For how many ticks of `show` it is known where their lines stand, and which tick of the program is there: ten minutes.
pub(crate) const LASTS: u64 = 10 * 60 * 120;

/// Why a recording ends where a tick has computed for longer than that.
const LASTED: &str = "a tick of an island has computed for more than ten minutes";

/// What this adds to a recording; none where it does not even begin one.
fn behind(of: &Told) -> Option<io::Result<String>> {
    Some(match of {
        Told::Took { at, line, .. }
        | Told::Heard { at, line, .. }
        | Told::Lasted { at, line, .. } => Ok(script_line(*at, line).unwrap_or_default() + "\n"),
        Told::Swapped {
            from,
            project,
            confirm,
            ..
        } => match recorded(project.text()) {
            Some(text) => Ok(format!("{}\n{text}", swap_line(*from as u64 - 1, *confirm))),
            None => Err(io::Error::other(NOT_RECORDED)),
        },
        Told::Tick { .. } | Told::Moved { .. } | Told::PutOut { .. } => Ok(String::new()),
        _ => return None,
    })
}

/// Why a program cannot stand in a recording.
const NOT_RECORDED: &str = "a string of the program has a line ;; @ in it";

/// The program as it stands in a recording, or why it cannot.
pub fn as_recorded(project: &Project) -> Result<String, String> {
    let name = &project.program().name;
    recorded(project.text()).ok_or_else(|| format!("{name}: {NOT_RECORDED}"))
}
