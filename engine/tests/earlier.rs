//! What a program was before lies beside it, and one goes back to it: its files as they stood, and what one saw of it. What a
//! version does is not stated here (AGENTS.md rule 30).

use std::fs;
use std::path::PathBuf;

use fugator::files::{Watched, gathered};
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::versions::{Version, Versions, sum_of};
use fugator::{Texels, Value};

const FIRST: &str = "(+ 1 2)\n";
const SECOND: &str = "(+ 1 3)\n";
/// When what performs began, and when one goes back.
const WHEN: [&str; 2] = ["2026-12-30 19:00:00", "2026-12-30 20:00:00"];

/// A folder with programs, which goes with it.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-versions-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Folder(folder)
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).unwrap();
    }

    fn text(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }

    fn versions(&self) -> Versions {
        Versions::of(&self.0.join("a.fuga"))
    }

    /// The program with the modules that lie beside it.
    fn project(&self) -> Project {
        let root = fugator::files::Root::Path(self.0.join("a.fuga"));
        gathered(root, std::slice::from_ref(&self.0), None, None).unwrap()
    }

    fn files(&self) -> Vec<File> {
        self.versions().files_of(&self.project())
    }

    /// Keeps the program as it stands, at a moment of this number.
    fn keeps(&self, moment: usize) -> Version {
        let when = format!("2026-12-30 18:00:{moment:02}");
        let files = self.files();
        self.versions().keeps(&files, &when, None).unwrap()
    }

    fn goes_back(&self, to: &Version) -> Result<(), String> {
        let versions = self.versions();
        versions.goes_back(to, &self.files(), WHEN)
    }
}

fn picture(light: f32) -> Picture {
    let (size, texels) = (vec![640, 360], Texels::Float(vec![light; 640 * 360]));
    Picture::of(&Value::Raster { size, texels }).unwrap()
}

/// A version has its files as they stood, a folder that says when it began, and a small picture that other programs can read.
/// The same text lies there once.
#[test]
fn a_version_is_kept_once() {
    let folder = Folder::new("once");
    let versions = folder.versions();
    folder.write("a.fuga", FIRST);
    assert_eq!(versions.all(), Ok(Vec::new()));
    let files = folder.files();
    let first = versions
        .keeps(&files, "2026-12-30 18:05:59", Some(&picture(1.0)))
        .unwrap();
    assert_eq!(first.when(), ("2026-12-30", "18:05:59".to_string()));
    assert_eq!(first.sum(), sum_of(&files));
    let small = versions.picture(&first).unwrap();
    assert_eq!((small.size, small.rgba[0]), ([192, 108], 255));
    let lies = folder.0.join(".fugator/versions/a.fuga");
    let lies = fs::read_dir(lies).unwrap().next().unwrap().unwrap().path();
    assert_eq!(fs::read_to_string(lies.join("a.fuga")).unwrap(), FIRST);
    assert!(fs::read(lies.join("picture.png")).unwrap()[1..].starts_with(b"PNG"));
    folder.write("a.fuga", SECOND);
    let second = folder.keeps(2);
    assert_eq!(versions.picture(&second), None);
    // The first one again, later and seen otherwise: it stays the one that it was.
    let again = versions.keeps(&files, "2026-12-30 20:00:00", Some(&picture(0.0)));
    assert_eq!(again, Ok(first.clone()));
    assert_eq!(versions.picture(&first), Some(small));
    // One without a picture gets one.
    let files = folder.files();
    versions
        .keeps(&files, "2026-12-30 20:00:00", Some(&picture(0.0)))
        .unwrap();
    assert!(versions.picture(&second).is_some());
    assert_eq!(versions.all(), Ok(vec![second, first]));
}

/// Going back brings the files as they stood, and what stood there until then is kept, so that one goes on again. What the
/// program performs then is what it did.
#[test]
fn one_goes_back_and_on_again() {
    let folder = Folder::new("back");
    folder.write("a.fuga", FIRST);
    let first = folder.keeps(1);
    folder.write("a.fuga", SECOND);
    let before = folder.project();
    assert_eq!(folder.goes_back(&first), Ok(()));
    assert_eq!(folder.text("a.fuga"), FIRST);
    let all = folder.versions().all().unwrap();
    let [_, second] = all.as_slice() else {
        panic!("{all:?}");
    };
    assert_eq!(second.when().1, "19:00:00");
    assert_eq!(folder.goes_back(second), Ok(()));
    assert_eq!(folder.project(), before);
    // Where all is there already, nothing is kept and written.
    let written = fs::metadata(folder.0.join("a.fuga")).unwrap().modified();
    assert_eq!(folder.goes_back(second), Ok(()));
    let is_now = fs::metadata(folder.0.join("a.fuga")).unwrap().modified();
    assert_eq!(written.unwrap(), is_now.unwrap());
    assert_eq!(folder.versions().all().unwrap().len(), 2);
}

/// What is no program just now, as a bracket is missing, is kept as well: from now on, as it never was what performs.
#[test]
fn what_is_broken_does_not_get_lost() {
    let folder = Folder::new("broken");
    folder.write("a.fuga", FIRST);
    let (first, files) = (folder.keeps(1), folder.files());
    folder.write("a.fuga", "(+ 1");
    let versions = folder.versions();
    versions.goes_back(&first, &files, WHEN).unwrap();
    assert_eq!(folder.text("a.fuga"), FIRST);
    let broken = versions.all().unwrap().pop().unwrap();
    assert_eq!(versions.files(&broken).unwrap()[0].text, "(+ 1");
    assert_eq!(broken.when().1, "20:00:00");
}

const USES: &str = "(module a)\n(use b)\n(b/x)\n";
const MODULE: &str = "(module b)\n;; ---\n(defop x [] :-> Float 1.0)\n";

/// With several files all go back at once, as they stood, also a line that would divide a block. One that is gone is there
/// again, and one that the version does not have stays as it is.
#[test]
fn all_files_of_a_program_go_back() {
    let folder = Folder::new("files");
    folder.write("a.fuga", USES);
    folder.write("b.fuga", MODULE);
    folder.write("c.fuga", "(module c)\n");
    let first = folder.keeps(1);
    let names = |of: &Version| {
        let files = folder.versions().files(of).unwrap();
        let mut names: Vec<String> = files.into_iter().map(|of| of.name).collect();
        names.sort();
        names
    };
    // Only what the program reaches is a part of it.
    assert_eq!(names(&first), ["a.fuga", "b.fuga"]);
    fs::remove_file(folder.0.join("b.fuga")).unwrap();
    folder.write("a.fuga", FIRST);
    let second = folder.keeps(2);
    assert_eq!(names(&second), ["a.fuga"]);
    assert_eq!(folder.goes_back(&first), Ok(()));
    assert_eq!(
        (folder.text("a.fuga"), folder.text("b.fuga")),
        (USES.into(), MODULE.into())
    );
    assert_eq!(folder.goes_back(&second), Ok(()));
    assert_eq!(
        (folder.text("a.fuga"), folder.text("b.fuga")),
        (FIRST.into(), MODULE.into())
    );
    assert_eq!(folder.versions().all().unwrap().len(), 2);
    // What is the same in both is no reason to keep the one that performs with it a second time.
    assert_eq!(folder.goes_back(&first), Ok(()));
    assert_eq!(folder.goes_back(&second), Ok(()));
    assert_eq!(folder.versions().all().unwrap().len(), 2);
    // This one the program does not reach now, and it is another one than in the version: that is kept, too.
    let other = MODULE.replace("1.0", "2.0");
    folder.write("b.fuga", &other);
    assert_eq!(folder.goes_back(&first), Ok(()));
    assert_eq!(folder.text("b.fuga"), MODULE);
    let all = folder.versions().all().unwrap();
    let files = folder.versions().files(all.last().unwrap()).unwrap();
    assert!(files.iter().any(|of| of.text == other), "{files:?}");
    assert_eq!(folder.text("c.fuga"), "(module c)\n");
}

/// A program that is watched sees all files of a version at once, never a part of them.
#[test]
fn a_version_comes_as_a_whole() {
    let folder = Folder::new("whole");
    let (second, other) = (
        USES.replace("(b/x)", "(b/y)"),
        MODULE.replace("x []", "y []"),
    );
    folder.write("a.fuga", USES);
    folder.write("b.fuga", MODULE);
    let first = folder.keeps(1);
    folder.write("a.fuga", &second);
    folder.write("b.fuga", &other);
    let second = folder.keeps(2);
    let path = folder.0.join("a.fuga");
    let others = std::slice::from_ref(&folder.0);
    let (project, mut watched) = Watched::gathered_with(&path, others, &[], None).unwrap();
    let mut before = project;
    for (k, to) in [&first, &second, &first, &second].into_iter().enumerate() {
        folder.goes_back(to).unwrap();
        let seen = (0..500).find_map(|_| {
            std::thread::sleep(Watched::PAUSE);
            watched.look()
        });
        let project = seen.expect("it has changed").expect("it can be read");
        let texts: Vec<_> = project.files().map(|of| of.text.contains("y")).collect();
        assert_eq!(texts, [k % 2 == 1; 2]);
        assert_ne!(project, before);
        before = project;
    }
}

/// Where a file cannot be written, all stay as they are, and the reason stands there.
#[cfg(unix)]
#[test]
fn a_file_that_nobody_may_write_stays() {
    let folder = Folder::new("locked");
    folder.write("a.fuga", USES);
    folder.write("b.fuga", MODULE);
    let first = folder.keeps(1);
    folder.write("a.fuga", &USES.replace("(b/x)", "(+ 1.0 (b/x))"));
    folder.write("b.fuga", &MODULE.replace("1.0", "2.0"));
    let is_now = [folder.text("a.fuga"), folder.text("b.fuga")];
    let path = folder.0.join("b.fuga");
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    let why = folder.goes_back(&first).unwrap_err();
    assert!(why.contains("b.fuga"), "{why}");
    assert_eq!([folder.text("a.fuga"), folder.text("b.fuga")], is_now);
    // One that was written before, as it was not there, goes again.
    let path = folder.0.join("a.fuga");
    fs::remove_file(folder.0.join("b.fuga")).unwrap();
    folder.write("a.fuga", FIRST);
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    let why = folder.goes_back(&first).unwrap_err();
    assert!(why.contains("a.fuga"), "{why}");
    assert!(folder.text("a.fuga") == FIRST && !folder.0.join("b.fuga").exists());
}

/// Where a version cannot be kept, nothing of it is there, and one that is there stays.
#[test]
fn half_a_version_is_none() {
    let folder = Folder::new("half");
    folder.write("a.fuga", FIRST);
    let first = folder.keeps(1);
    let mut files = folder.files();
    // Nobody can write a file into one that is no folder.
    for name in ["b.fuga", "b.fuga/c.fuga"] {
        let (name, text) = (name.to_string(), MODULE.to_string());
        files.push(File { name, text });
    }
    let versions = folder.versions();
    assert!(versions.keeps(&files, WHEN[0], None).is_err());
    let kept = fs::read_dir(folder.0.join(".fugator/versions/a.fuga")).unwrap();
    assert_eq!(kept.count(), 1);
    assert_eq!(versions.all(), Ok(vec![first]));
}

/// What someone has changed in a version is no version any more that one goes back to, and stays as it is. What else lies
/// there, as systems leave it, does not matter.
#[test]
fn a_version_that_is_not_whole_is_found_out() {
    let folder = Folder::new("changed");
    folder.write("a.fuga", FIRST);
    let first = folder.keeps(1);
    let kept = folder.0.join(".fugator/versions/a.fuga");
    fs::write(kept.join(".DS_Store"), "x").unwrap();
    fs::create_dir(kept.join("mine")).unwrap();
    let lies = |of: &Version| {
        let there = fs::read_dir(&kept).unwrap().flatten();
        let mut there = there.map(|of| of.path());
        let is_it = |path: &PathBuf| path.to_str().unwrap().ends_with(of.sum());
        there.find(is_it).unwrap()
    };
    fs::write(lies(&first).join("Thumbs.db"), [0xff, 0]).unwrap();
    fs::write(lies(&first).join(".a.fuga"), "x").unwrap();
    // Someone has opened it there as a program.
    let there = Versions::of(&lies(&first).join("a.fuga"));
    there.keeps(&folder.files(), WHEN[0], None).unwrap();
    assert!(folder.versions().files(&first).is_ok());
    assert_eq!(folder.versions().all(), Ok(vec![first.clone()]));
    fs::write(lies(&first).join("a.fuga"), "mine").unwrap();
    folder.write("a.fuga", SECOND);
    let why = folder.goes_back(&first).unwrap_err();
    assert!(why.contains("as they were kept"), "{why}");
    assert_eq!(folder.text("a.fuga"), SECOND);
    // The same text is kept anew beside it.
    folder.write("a.fuga", FIRST);
    let again = folder.keeps(2);
    assert_ne!(again, first);
    assert_eq!(folder.versions().files(&again).unwrap()[0].text, FIRST);
    fs::write(lies(&again).join("picture.png"), "no picture").unwrap();
    assert_eq!(folder.versions().picture(&again), None);
}

/// A module that lies elsewhere belongs to other programs, too, and is no part of a version. So does one on a shelf, also of a
/// program that lies there itself: this one is kept.
#[test]
fn what_lies_elsewhere_stays_as_it_is() {
    let (folder, elsewhere) = (Folder::new("own"), Folder::new("shared"));
    folder.write("a.fuga", USES);
    elsewhere.write("b.fuga", MODULE);
    let from = |of: &Folder| {
        let root = fugator::files::Root::Path(folder.0.join("a.fuga"));
        gathered(root, std::slice::from_ref(&of.0), None, None).unwrap()
    };
    let project = from(&elsewhere);
    assert_eq!(project.files().count(), 2);
    let names = |versions: &Versions, project: &Project| {
        let files = versions.files_of(project).into_iter();
        files.map(|of| of.name).collect::<Vec<_>>()
    };
    assert_eq!(names(&folder.versions(), &project), ["a.fuga"]);
    folder.write("b.fuga", MODULE);
    let project = from(&folder);
    assert_eq!(names(&folder.versions(), &project), ["a.fuga", "b.fuga"]);
    let on_a_shelf = Versions::beside(&folder.0.join("a.fuga"), std::slice::from_ref(&folder.0));
    assert_eq!(names(&on_a_shelf, &project), ["a.fuga"]);
}

/// A module that a link leads to lies elsewhere: it is no part of a version, and one does not go back to a file there.
#[cfg(unix)]
#[test]
fn a_link_leads_elsewhere() {
    use std::os::unix::fs::symlink;
    let (folder, elsewhere) = (Folder::new("links"), Folder::new("linked"));
    folder.write("a.fuga", USES);
    folder.write("b.fuga", MODULE);
    let first = folder.keeps(1);
    let other = MODULE.replace("1.0", "2.0");
    elsewhere.write("b.fuga", &other);
    fs::remove_file(folder.0.join("b.fuga")).unwrap();
    symlink(elsewhere.0.join("b.fuga"), folder.0.join("b.fuga")).unwrap();
    let names: Vec<String> = folder.files().into_iter().map(|of| of.name).collect();
    assert_eq!(names, ["a.fuga"]);
    let other_use = USES.replace("(b/x)", "(+ 1.0 (b/x))");
    folder.write("a.fuga", &other_use);
    let files = folder.files();
    let now = folder.text("a.fuga");
    // Where the same stands there, there is nothing to write.
    elsewhere.write("b.fuga", MODULE);
    assert_eq!(folder.versions().goes_back(&first, &files, WHEN), Ok(()));
    assert_eq!(folder.text("a.fuga"), USES);
    folder.write("a.fuga", &other_use);
    elsewhere.write("b.fuga", &other);
    for is_there in [true, false] {
        if !is_there {
            fs::remove_file(elsewhere.0.join("b.fuga")).unwrap();
        }
        let why = folder.versions().goes_back(&first, &files, WHEN);
        assert!(why.unwrap_err().contains("somewhere else"));
        assert_eq!(folder.text("a.fuga"), now);
        assert_eq!(elsewhere.0.join("b.fuga").exists(), is_there);
    }
    // The program itself may be one: that is the file that performs.
    let through = Folder::new("through");
    symlink(folder.0.join("a.fuga"), through.0.join("a.fuga")).unwrap();
    folder.write("a.fuga", FIRST);
    let kept = through.keeps(1);
    folder.write("a.fuga", SECOND);
    assert_eq!(through.goes_back(&kept), Ok(()));
    assert_eq!(folder.text("a.fuga"), FIRST);
}
