//! What the commands read from files and write into them: a program with its modules, and a recording.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::command::Told;
use crate::play::{recorded, script_line};
use crate::project::{File, Project};

/// Where the program itself comes from.
#[derive(Clone, Debug)]
pub enum Root {
    Path(PathBuf),
    /// It is there already, under this name.
    Text(File),
}

/// The program with the modules it reaches, which lie in these files, and in the files `*.fuga` of
/// these folders. What an answer calls a file leaves out the folder `within`. The error says which file
/// cannot be read, or why they make no program.
pub fn gathered(root: Root, others: &[PathBuf], within: &Path) -> Result<Project, String> {
    let paths = files_of(others)?;
    // Each file once, whichever way it was named.
    let mut seen = Vec::new();
    let mut is_new = |path: &Path| {
        // What is no file, such as a pipe, has no such path.
        let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let new = !seen.contains(&real);
        seen.push(real);
        new
    };
    let program = match root {
        Root::Path(path) => {
            is_new(&path);
            file(&path, within)?
        }
        Root::Text(file) => file,
    };
    let mut others = Vec::new();
    for path in paths {
        if is_new(&path) {
            others.push(file(&path, within)?);
        }
    }
    Project::new(program, others)
}

/// These files, and in the place of each folder its files that hold Fuga.
pub fn files_of(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            files.extend(programs_in(path).map_err(|e| told(path, &e))?);
        } else {
            files.push(path.clone());
        }
    }
    Ok(files)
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

fn file(path: &Path, within: &Path) -> Result<File, String> {
    let name = path.strip_prefix(within).unwrap_or(path);
    let text = std::fs::read_to_string(path).map_err(|e| told(name, &e))?;
    Ok(File {
        name: name.display().to_string(),
        text,
    })
}

/// A problem with a file, as one line.
pub fn told(path: &Path, problem: &io::Error) -> String {
    format!("{}: {problem}", path.display())
}

/// A recording on its way into a file.
#[derive(Debug)]
pub struct Record {
    to: PathBuf,
    /// What it begins with.
    program: String,
    /// The file, once something has come of the performance.
    file: Option<std::fs::File>,
}

impl Record {
    /// A recording of this program into a file that is not there yet.
    pub fn of(project: &Project, to: &Path) -> Result<Record, String> {
        let name = &project.program().name;
        let program = recorded(project.text())
            .ok_or_else(|| format!("{name}: a string of the program has a line ;; @ in it"))?;
        if to.exists() {
            return Err(format!("{}: there is a file already", to.display()));
        }
        Ok(Record {
            to: to.to_path_buf(),
            program,
            file: None,
        })
    }

    /// Writes down what is told, as far as it belongs in a recording: the program, in a file that was
    /// not there before, and each line that was taken, at once, so that all of them are there however
    /// the performance ends. A program that gives no tick leaves no file.
    pub fn hear(&mut self, of: &Told) -> Result<(), String> {
        self.write(of).map_err(|e| told(&self.to, &e))
    }

    fn write(&mut self, of: &Told) -> io::Result<()> {
        if !matches!(of, Told::Took { .. } | Told::Tick { .. }) {
            return Ok(());
        }
        let file = match &mut self.file {
            Some(file) => file,
            none => {
                let mut file = std::fs::File::create_new(&self.to)?;
                file.write_all(self.program.as_bytes())?;
                none.insert(file)
            }
        };
        if let Told::Took { at, line } = of {
            let line = script_line(*at, line).unwrap_or_default() + "\n";
            file.write_all(line.as_bytes())?;
        }
        Ok(())
    }
}
