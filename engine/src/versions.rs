//! What a program was before: versions of it that one goes back to. They lie beside it in the hidden folder
//! `.fugator/versions`, which has a folder for each program by the name of its file, as the one of what is `Stored` has,
//! and in that a folder for each version: its files as they stood, and a small picture of what one saw last of it. So one
//! can look at them and take a file out of them without this engine, too.
//!
//! The name of such a folder says when the version began, and it ends with the sum of its files: so the same text lies
//! there once, and a version that is not whole, or that someone has changed, is found out.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf, absolute};

use crate::disk::sum;
use crate::files::{Rewritten, as_it_stands, put_all_back, shelves, told, writes_whole};
use crate::medium::{Fit, Onto, Placed};
use crate::picture::{self, Picture};
use crate::project::{File, Project};

/// Where they lie in the folder of a program.
const KEPT: &str = ".fugator/versions";
/// The picture of a version beside its files.
const PICTURE: &str = "picture.png";
/// How many texels the longer side of a small picture has at most.
const SIDE: u32 = 192;
/// Why one cannot go back to a version.
const NOT_WHOLE: &str = "its files are not all there as they were kept";

/// A version that is kept. The first in their order is the one that began first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The name of its folder, such as `2026-12-30 18-05-59 0123456789abcdef`.
    name: String,
}

impl Version {
    fn of(name: String) -> Option<Version> {
        let (when, sum) = name.rsplit_once(' ')?;
        let is_a_sum = sum.len() == 16 && sum.bytes().all(|of| of.is_ascii_hexdigit());
        (is_a_sum && when.contains(' ')).then_some(Version { name })
    }

    fn parts(&self) -> (&str, &str) {
        self.name.rsplit_once(' ').unwrap_or_default()
    }

    /// The day on which it began, and the time of that day, as the clocks of the computer showed them.
    pub fn when(&self) -> (&str, String) {
        let (day, time) = self.parts().0.split_once(' ').unwrap_or_default();
        (day, time.replace('-', ":"))
    }

    /// The sum of its files, as [`sum_of`] gives it.
    pub fn sum(&self) -> &str {
        self.parts().1
    }
}

/// A small picture: its width and height, and row by row red, green, blue and the opacity of each texel in sRGB.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Small {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

/// Where the versions of a program lie. Its files are called by their paths from its folder on, with `/` between the parts.
#[derive(Clone, Debug)]
pub struct Versions {
    folder: PathBuf,
    /// The name of its own file.
    program: String,
    kept: PathBuf,
}

impl Versions {
    /// Those of the program in this file.
    pub fn of(program: &Path) -> Versions {
        let folder = program.parent().unwrap_or(Path::new("")).to_path_buf();
        let program = program.file_name().unwrap_or_default().to_string_lossy();
        Versions {
            kept: folder.join(KEPT).join(&*program),
            program: program.into_owned(),
            folder,
        }
    }

    /// The files of this program as they stand in its folder. One that lies elsewhere belongs to other programs, too, and is
    /// none of them.
    pub fn files_of(&self, project: &Project) -> Vec<File> {
        let whole = |path: &Path| absolute(path).unwrap_or_else(|_| path.to_path_buf());
        // The one of a program without a folder in its name is where the engine was called.
        let folder = whole(&self.folder.join("."));
        let shelves: Vec<PathBuf> = shelves().iter().map(|of| whole(of)).collect();
        let files = project.files().filter_map(|of| {
            let path = whole(Path::new(&of.name));
            if shelves.iter().any(|shelf| path.starts_with(shelf)) {
                return None;
            }
            let parts = path.strip_prefix(&folder).ok()?.components();
            let parts = parts.map(|part| match part {
                Component::Normal(part) => part.to_str(),
                _ => None,
            });
            let name = parts.collect::<Option<Vec<_>>>()?.join("/");
            let text = as_it_stands(&path, &of.text);
            self.counts(&name).then_some(File { name, text })
        });
        files.collect()
    }

    /// Whether a file of this name belongs to a version, and is not the picture or something that the system has put there.
    fn counts(&self, name: &str) -> bool {
        let last = name.rsplit('/').next().unwrap_or(name);
        name == self.program || last.ends_with(".fuga") && !last.starts_with('.')
    }

    /// All that are kept, the one that began first first.
    pub fn all(&self) -> Result<Vec<Version>, String> {
        let there = match fs::read_dir(&self.kept) {
            Ok(there) => there,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(told(&self.kept, &e)),
        };
        let names = there.flatten().map(|of| of.file_name().into_string());
        let mut all: Vec<Version> = names.flatten().filter_map(Version::of).collect();
        all.sort();
        Ok(all)
    }

    /// Keeps these files, which began at this moment as in `2026-12-30 18:05:59`, with what one saw last of them. Where a
    /// version has them already it is that one, which gets the picture if it has none.
    pub fn keeps(
        &self,
        files: &[File],
        when: &str,
        picture: Option<&Picture>,
    ) -> Result<Version, String> {
        let sum = sum_of(files);
        // One that someone has changed there stays as it is, and is not this one.
        let has_them = |of: &Version| of.sum() == sum && self.files(of).is_ok();
        let version = match self.all()?.into_iter().find(has_them) {
            Some(there) => there,
            None => {
                let name = format!("{} {sum}", when.replace(':', "-"));
                let version = Version { name };
                let folder = self.folder_of(&version);
                for of in files {
                    writes(&folder.join(&of.name), of.text.as_bytes())?;
                }
                version
            }
        };
        let path = self.folder_of(&version).join(PICTURE);
        if let Some(picture) = picture.filter(|_| !path.exists()) {
            writes(&path, &small(picture).png())?;
        }
        Ok(version)
    }

    fn folder_of(&self, version: &Version) -> PathBuf {
        self.kept.join(&version.name)
    }

    /// The files of a version. The error says why they are not there as they were.
    pub fn files(&self, version: &Version) -> Result<Vec<File>, String> {
        let folder = self.folder_of(version);
        let mut files = Vec::new();
        self.reads(&folder, "", &mut files)
            .map_err(|e| told(&folder, &e))?;
        match sum_of(&files) == version.sum() {
            true => Ok(files),
            false => Err(format!("{}: {NOT_WHOLE}", folder.display())),
        }
    }

    /// Reads what lies in this folder, whose way from the one of the version on is `within`.
    fn reads(&self, folder: &Path, within: &str, files: &mut Vec<File>) -> io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let (name, of) = (format!("{within}{name}"), entry.file_type()?);
            if of.is_dir() {
                self.reads(&entry.path(), &format!("{name}/"), files)?;
            } else if of.is_file() && self.counts(&name) {
                let text = fs::read_to_string(entry.path())?;
                files.push(File { name, text });
            }
        }
        Ok(())
    }

    /// The small picture of a version; none where it has none, or one that another program has written.
    pub fn picture(&self, version: &Version) -> Option<Small> {
        let file = fs::read(self.folder_of(version).join(PICTURE)).ok()?;
        let (size, rgba) = picture::read(&file)?;
        Some(Small { size, rgba })
    }

    /// What stands in the file of this name now; none where it is not there.
    pub fn stands(&self, name: &str) -> Result<Option<String>, String> {
        let path = self.folder.join(name);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(told(&path, &e)),
        }
    }

    /// Goes back to a version, while the program has the files of these names: writes each file of it that is another one now,
    /// all of them or none. What stands there until then is kept before, from this moment on, unless a version has it, so
    /// that nothing gets lost. A file that the version does not have stays as it is.
    pub fn goes_back(&self, to: &Version, now: &[File], when: &str) -> Result<(), String> {
        let back = self.files(to)?;
        let names = now.iter().chain(&back).map(|of| &of.name);
        let names: BTreeSet<&String> = names.collect();
        let mut stand = Vec::new();
        for name in names {
            let text = self.stands(name)?;
            stand.extend(text.map(|text| File {
                name: name.clone(),
                text,
            }));
        }
        let is_own = |of: &File| now.iter().any(|own| own.name == of.name);
        let (mut new, mut others, mut has_all) = (Vec::new(), Vec::new(), true);
        for of in back {
            let path = self.folder.join(&of.name);
            match stand.iter().find(|there| there.name == of.name) {
                None => new.push((path, of.text)),
                Some(there) if there.text == of.text => {}
                Some(there) => {
                    has_all &= is_own(there);
                    others.push(Rewritten {
                        path,
                        from: there.text.clone(),
                        to: of.text,
                    });
                }
            }
        }
        if !others.is_empty() {
            // A file that no version of the program would have by now comes in only where something in it would get lost.
            stand.retain(|of| !has_all || is_own(of));
            self.keeps(&stand, when, None)?;
        }
        // Nothing reads a new one before the others are written.
        let mut done = Ok(());
        for (path, text) in &new {
            done = done.and_then(|()| writes(path, text.as_bytes()));
        }
        let done = done.and_then(|()| put_all_back(&others));
        if done.is_err() {
            for (path, _) in &new {
                let _ = fs::remove_file(path);
            }
        }
        done
    }
}

/// Writes a new file, with the folders on the way to it.
fn writes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
    let written = folder.and_then(|()| writes_whole(path, bytes));
    written.map_err(|e| told(path, &e))
}

/// What tells these files from others, in whatever order they come.
pub fn sum_of(files: &[File]) -> String {
    let mut files: Vec<&File> = files.iter().collect();
    files.sort_by_key(|of| &of.name);
    let mut bytes = Vec::new();
    for of in files {
        for part in [&of.name, &of.text] {
            bytes.extend((part.len() as u64).to_le_bytes());
            bytes.extend(part.as_bytes());
        }
    }
    format!("{:016x}", sum(&bytes))
}

/// The same picture with at most so many texels as a small one has, as one sees it on a screen.
fn small(picture: &Picture) -> Picture {
    let (width, height) = picture.size();
    let long = width.max(height).max(SIDE);
    let side = |of: u32| {
        let texels = u64::from(of) * u64::from(SIDE) / u64::from(long);
        u32::try_from(texels).unwrap_or(SIDE).max(1)
    };
    let onto = Onto {
        size: [width, height].map(side),
        fit: Fit::Stretch,
    };
    Picture::from(&Placed::of(picture, onto, 1))
}
