//! Says of the engine what it is built from, as a number of all its sources: what an island leaves to the next start of its
//! program only the same engine can read (`src/bytes.rs`).

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=src");
    let mut files = Vec::new();
    finds(Path::new("src"), &mut files)?;
    files.sort_unstable();
    let mut all = DefaultHasher::new();
    for file in files {
        // On every system the same one.
        let parts = file.components();
        let name: Vec<_> = parts
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect();
        let lines: Vec<String> = fs::read_to_string(&file)?
            .lines()
            .map(String::from)
            .collect();
        (name, lines).hash(&mut all);
    }
    println!("cargo::rustc-env=FUGATOR_BUILT_FROM={:016x}", all.finish());
    Ok(())
}

/// All files in this folder and those in it.
fn finds(folder: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        match path.is_dir() {
            true => finds(&path, files)?,
            false => files.push(path),
        }
    }
    Ok(())
}
