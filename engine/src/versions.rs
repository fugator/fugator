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
use std::time::Duration;

use crate::disk::sum;
use crate::files::{
    Rewritten, as_it_stands, bytes_of, put_together, shelves, text_of, told, writes_new,
};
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
const ELSEWHERE: &str = "it leads to somewhere else, so it stays as it is";
/// How often it tries to give a folder its name, and how long it waits between two times.
const TRIES: usize = 10;
const PAUSE: Duration = Duration::from_millis(50);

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
    /// Where the modules lie that every program finds.
    shelves: Vec<PathBuf>,
}

impl Versions {
    /// Those of the program in this file.
    pub fn of(program: &Path) -> Versions {
        Versions::beside(program, &shelves())
    }

    /// The same where the modules for every program lie on these [`shelves`].
    pub fn beside(program: &Path, shelves: &[PathBuf]) -> Versions {
        let folder = program.parent().unwrap_or(Path::new("")).to_path_buf();
        let program = program.file_name().unwrap_or_default().to_string_lossy();
        Versions {
            kept: folder.join(KEPT).join(&*program),
            program: program.into_owned(),
            folder,
            shelves: shelves.iter().map(|of| whole(of)).collect(),
        }
    }

    /// The files of this program as they stand in its folder: its own, and each module that lies there, but not on a shelf.
    /// One that lies elsewhere, or that a link leads to, belongs to other programs, too, and is none of them.
    pub fn files_of(&self, project: &Project) -> Vec<File> {
        // The one of a program without a folder in its name is where the engine was called.
        let folder = whole(&self.folder.join("."));
        let files = project.files().filter_map(|of| {
            let path = whole(Path::new(&of.name));
            let parts = path.strip_prefix(&folder).ok()?.components();
            let parts = parts.map(|part| match part {
                Component::Normal(part) => part.to_str(),
                _ => None,
            });
            let name = parts.collect::<Option<Vec<_>>>()?.join("/");
            let is_on_a_shelf = self.shelves.iter().any(|shelf| path.starts_with(shelf));
            let is_shared = name != self.program && (is_on_a_shelf || !self.lies_here(&name));
            if is_shared || !self.counts(&name) {
                return None;
            }
            let text = as_it_stands(&path, &of.text);
            Some(File { name, text })
        });
        files.collect()
    }

    /// Whether the file of this name lies in the folder, or would lie there, and no link leads from it to elsewhere. The one of
    /// the program does, wherever that is.
    fn lies_here(&self, name: &str) -> bool {
        let folder = self.folder.join(".");
        let path = folder.join(name);
        let mut there = path.ancestors();
        let there = there.find(|of| fs::symlink_metadata(of).is_ok());
        let real = there.and_then(|of| fs::canonicalize(of).ok());
        name == self.program
            || match fs::canonicalize(&folder) {
                Ok(folder) => real.is_some_and(|of| of.starts_with(folder)),
                // Some drives of a network cannot say it.
                Err(_) => true,
            }
    }

    /// Whether a file of this name belongs to a version, and is not the picture or something that the system has put there.
    fn counts(&self, name: &str) -> bool {
        let is_hidden = name.split('/').any(|part| part.starts_with('.'));
        name == self.program || name.ends_with(".fuga") && !is_hidden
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
    /// version has them already it is that one, which gets the picture if it has none. A new one is there as a whole or not at
    /// all.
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
                // What has another ending is no version.
                let part = format!("{}.{}.part", version.name, std::process::id());
                let (part, folder) = (self.kept.join(part), self.folder_of(&version));
                let mut files = files.iter();
                let written = files.try_for_each(|of| writes_new(&part.join(&of.name), &of.text));
                let written = written.and_then(|()| renames(&part, &folder));
                if written.is_err() {
                    let _ = fs::remove_dir_all(&part);
                }
                written?;
                version
            }
        };
        let path = self.folder_of(&version).join(PICTURE);
        if let Some(picture) = picture.filter(|_| !path.exists()) {
            writes_new(&path, small(picture).png())?;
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
            let of = entry.file_type()?;
            if of.is_dir() && !name.starts_with('.') {
                self.reads(&entry.path(), &format!("{within}{name}/"), files)?;
                continue;
            }
            let name = format!("{within}{name}");
            if of.is_file() && self.counts(&name) {
                let text = fs::read_to_string(entry.path())?;
                files.push(File { name, text });
            }
        }
        Ok(())
    }

    /// The small picture of a version; none where it has none, or one that another program has written.
    pub fn picture(&self, version: &Version) -> Option<Small> {
        let file = bytes_of(&self.folder_of(version).join(PICTURE)).ok()?;
        let (size, rgba) = picture::read(&file)?;
        Some(Small { size, rgba })
    }

    /// What stands in the file of this name now; none where it is not there.
    pub fn stands(&self, name: &str) -> Result<Option<String>, String> {
        let path = self.folder.join(name);
        match text_of(&path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(told(&path, &e)),
        }
    }

    /// Goes back to a version, while the program has these files: writes each file of it that is another one now, all of them
    /// or none. What stands there until then is kept before, unless a version has it, so that nothing gets lost: from the
    /// first of these moments on if it is what the program has, or else from the second one. A file that the version does not
    /// have stays as it is.
    pub fn goes_back(
        &self,
        to: &Version,
        now: &[File],
        [began, is_now]: [&str; 2],
    ) -> Result<(), String> {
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
            let there = stand.iter().find(|there| there.name == of.name);
            if there.is_some_and(|there| there.text == of.text) {
                continue;
            }
            if !self.lies_here(&of.name) {
                return Err(format!("{}: {ELSEWHERE}", path.display()));
            }
            match there {
                None => new.push((path, of.text)),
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
            let when = match sum_of(&stand) == sum_of(now) {
                true => began,
                false => is_now,
            };
            self.keeps(&stand, when, None)?;
        }
        put_together(&new, &others)
    }
}

/// Gives a folder another name. Where someone still looks at a file in it, as what looks for viruses does with a new one,
/// Windows refuses that, so it tries again for a moment.
fn renames(from: &Path, to: &Path) -> Result<(), String> {
    let mut tries = 1;
    loop {
        match fs::rename(from, to) {
            Err(_) if tries < TRIES => std::thread::sleep(PAUSE),
            done => return done.map_err(|e| told(to, &e)),
        }
        tries += 1;
    }
}

/// The path from the root of the disk on.
fn whole(path: &Path) -> PathBuf {
    absolute(path).unwrap_or_else(|_| path.to_path_buf())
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
