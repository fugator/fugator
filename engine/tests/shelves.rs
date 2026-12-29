//! Folders whose modules every program finds (ADR-0073, P9): which file holds the module of a `use`, where several could.
//! What a program says is compared with what the engine itself says of the same modules in a folder of the program.

use std::path::{Path, PathBuf};
use std::time::Duration;

use fugator::files::{Root, SHELVES, Watched, gathered, gathered_with, shelves, shelves_beside};
use fugator::project::Project;

/// A folder that is gone again behind the test.
struct Folder(PathBuf);

impl Folder {
    fn of(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder = format!("fugator-{}-shelves-{name}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(folder));
        for (file, text) in files {
            folder.write(file, text.as_bytes());
        }
        folder
    }

    fn write(&self, file: &str, text: &[u8]) {
        let file = self.0.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        // A clock of files tells apart what lies that far apart.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(file, text).unwrap();
    }

    fn shelves(&self) -> Vec<PathBuf> {
        SHELVES.map(|name| self.0.join(name)).to_vec()
    }

    /// The show in the folder `show`, with what every show finds.
    fn show(&self) -> Result<Project, String> {
        let show = self.0.join("show");
        let root = Root::Path(show.join("show.fuga"));
        gathered_with(root, &[show], &self.shelves(), None, Some(&self.0))
    }

    /// The files of the show, by their names.
    fn files(&self) -> Vec<String> {
        let show = self.show().unwrap();
        show.files().map(|of| of.name.replace('\\', "/")).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const SHOW: (&str, &str) = ("show/show.fuga", "(use weich)\n(f 1.0)");

/// The module comes from the show, else from one's own, else from those that come with Fugator, and each of them gives the
/// program that it gives in the folder of the show (MOD-33).
#[test]
fn the_nearest_module_is_taken() {
    let module =
        |number: u32| format!("(module weich)\n(defop f [(x Float)] -> Float (* {number}.0 x))");
    let folder = Folder::of("nearest", &[SHOW]);
    for (k, place) in ["nodes/a", "my-nodes/z", "show/m"].into_iter().enumerate() {
        folder.write(&format!("{place}.fuga"), module(k as u32).as_bytes());
        let named = [SHOW.0.to_string(), format!("{place}.fuga")];
        assert_eq!(folder.files(), named);
        let alone = Folder::of("alone", &[SHOW, ("show/m.fuga", &module(k as u32))]);
        assert_eq!(folder.show().unwrap().text(), alone.show().unwrap().text());
    }
}

/// A module from a shelf reaches others in the same way, and one that nothing reaches is not part of the program.
#[test]
fn a_module_of_a_shelf_reaches_others() {
    let files = [
        SHOW,
        (
            "nodes/weich.fuga",
            "(module weich)\n(use kern)\n(defop f [(x Float)] -> Float (g x))",
        ),
        (
            "nodes/kern.fuga",
            "(module kern)\n(defop g [(x Float)] -> Float x)",
        ),
        (
            "nodes/other.fuga",
            "(module other)\n(defop f [(x Float)] -> Float x)",
        ),
    ];
    let folder = Folder::of("others", &files);
    assert_eq!(
        folder.files(),
        ["show/show.fuga", "nodes/weich.fuga", "nodes/kern.fuga"]
    );
    folder.write(
        "my-nodes/kern.fuga",
        b"(module kern)\n(defop g [(x Float)] -> Float 2.0)",
    );
    assert_eq!(
        folder.files(),
        ["show/show.fuga", "nodes/weich.fuga", "my-nodes/kern.fuga"]
    );
}

/// What someone is typing at keeps its place: no other module of this name comes instead, and the error is in that file.
#[test]
fn a_broken_file_keeps_its_place() {
    let files = [
        SHOW,
        (
            "nodes/weich.fuga",
            "(module weich)\n(defop f [(x Float)] -> Float x)",
        ),
    ];
    let folder = Folder::of("broken", &files);
    for place in ["my-nodes", "show"] {
        let file = format!("{place}/weich.fuga");
        folder.write(
            &file,
            b"(module weich)\n(defop f [(x Float)] -> Float (* 2.0 x)",
        );
        assert_eq!(folder.files(), [SHOW.0, &file]);
        std::fs::remove_file(folder.0.join(&file)).unwrap();
    }
}

/// A file that no program reaches stops none, whatever is in it; one that is reached and is no text says so.
#[test]
fn what_is_not_reached_stops_nothing() {
    let files = [
        SHOW,
        (
            "nodes/weich.fuga",
            "(module weich)\n(defop f [(x Float)] -> Float x)",
        ),
        ("nodes/twice.fuga", "(module twice)"),
        ("nodes/twice-2.fuga", "(module twice)"),
        ("nodes/half.fuga", "(module half"),
        ("nodes/several.fuga", "(module a)\n;; ---\n(module b)"),
    ];
    let folder = Folder::of("stops", &files);
    folder.write("nodes/letters.fuga", b"; gr\xfcn\n(module letters)");
    assert_eq!(folder.files(), [SHOW.0, "nodes/weich.fuga"]);
    folder.write(SHOW.0, b"(use letters)\n1");
    let problem = folder.show().unwrap_err();
    assert!(problem.contains("letters.fuga: "), "{problem}");
}

/// Where a `use` names a module of the library, that is the one, whatever lies on a shelf.
#[test]
fn a_shelf_hides_nothing_of_the_library() {
    let files = [
        ("show/show.fuga", "(use core)\n1"),
        ("nodes/core.fuga", "(module core)"),
    ];
    let folder = Folder::of("library", &files);
    assert_eq!(folder.files(), ["show/show.fuga"]);
}

/// A performance hears of a change on a shelf that is one of its program, also of a module that comes before the one it
/// had, and of a shelf that was not there.
#[test]
fn a_change_on_a_shelf_is_seen() {
    let files = [
        SHOW,
        (
            "nodes/weich.fuga",
            "(module weich)\n(defop f [(x Float)] -> Float x)",
        ),
    ];
    let folder = Folder::of("changes", &files);
    let show = folder.0.join("show");
    let program = show.join("show.fuga");
    let (_, mut files) =
        Watched::gathered_with(&program, &[show], &folder.shelves(), None).unwrap();
    assert!(files.can_change());
    let mut seen = || (0..100).filter_map(|_| files.look()).collect::<Vec<_>>();
    assert!(seen().is_empty());
    folder.write(
        "nodes/weich.fuga",
        b"(module weich)\n(defop f [(x Float)] -> Float 3.0)",
    );
    let [Ok(changed)] = &seen()[..] else { panic!() };
    assert!(changed.text().contains("3.0"));
    folder.write("nodes/other.fuga", b"(module other)");
    assert!(seen().is_empty());
    folder.write(
        "my-nodes/weich.fuga",
        b"(module weich)\n(defop f [(x Float)] -> Float 4.0)",
    );
    let [Ok(changed)] = &seen()[..] else { panic!() };
    assert!(changed.text().contains("4.0"));
}

/// While a file of the program is saved, it may be empty or gone for a moment. No other module of its name comes instead, and
/// one that stays empty is the reason that nothing new plays. Only once it is taken away for good, the next one counts.
#[test]
fn a_file_that_is_saved_keeps_its_place() {
    let module = |number: u32| format!("(module weich)\n(defop f [(x Float)] -> Float {number}.0)");
    let files = [
        SHOW,
        ("nodes/weich.fuga", &*module(1)),
        ("my-nodes/weich.fuga", &*module(2)),
    ];
    let folder = Folder::of("saved", &files);
    let show = folder.0.join("show");
    let program = show.join("show.fuga");
    let (_, mut files) =
        Watched::gathered_with(&program, &[show], &folder.shelves(), None).unwrap();
    let mut seen = |looks: usize| (0..looks).filter_map(|_| files.look()).collect::<Vec<_>>();
    assert!(seen(100).is_empty());
    // As many looks as there are in half a second.
    folder.write("my-nodes/weich.fuga", b"");
    assert!(seen(10).is_empty());
    folder.write("my-nodes/weich.fuga", module(3).as_bytes());
    let [Ok(changed)] = &seen(100)[..] else {
        panic!()
    };
    assert!(changed.text().contains("3.0"));
    std::fs::remove_file(folder.0.join("my-nodes/weich.fuga")).unwrap();
    assert!(seen(10).is_empty());
    folder.write("my-nodes/weich.fuga", module(4).as_bytes());
    let [Ok(changed)] = &seen(100)[..] else {
        panic!()
    };
    assert!(changed.text().contains("4.0"));
    folder.write("my-nodes/weich.fuga", b"\n");
    let [Err(problem)] = &seen(100)[..] else {
        panic!()
    };
    assert!(problem.contains("weich.fuga: "), "{problem}");
    std::fs::remove_file(folder.0.join("my-nodes/weich.fuga")).unwrap();
    let [Ok(changed)] = &seen(100)[..] else {
        panic!()
    };
    assert!(changed.text().contains("1.0"));
}

/// What a file has in it is moved into another one, under another name: the empty one is none of the program any more. And a
/// program that is broken for a moment forgets no file.
#[test]
fn an_empty_file_that_nothing_asks_for_stops_nothing() {
    let module = |name: &str, number: u32| {
        format!("(module {name})\n(defop f [(x Float)] -> Float {number}.0)")
    };
    let files = [
        SHOW,
        ("nodes/weich.fuga", &*module("weich", 1)),
        ("my-nodes/weich.fuga", &*module("weich", 2)),
    ];
    let folder = Folder::of("moved", &files);
    let show = folder.0.join("show");
    let program = show.join("show.fuga");
    let (_, mut files) =
        Watched::gathered_with(&program, &[show], &folder.shelves(), None).unwrap();
    let mut seen = |looks: usize| (0..looks).filter_map(|_| files.look()).collect::<Vec<_>>();
    folder.write("show/show.fuga", b"(use weich)\n(f 1.0");
    assert!(!seen(100).is_empty());
    folder.write("my-nodes/weich.fuga", b"");
    folder.write("show/show.fuga", SHOW.1.as_bytes());
    assert!(seen(10).is_empty());
    assert!(matches!(&seen(100)[..], [Err(_)]));
    folder.write("my-nodes/neu.fuga", module("neu", 3).as_bytes());
    folder.write("show/show.fuga", SHOW.1.replace("weich", "neu").as_bytes());
    let [Ok(changed)] = &seen(100)[..] else {
        panic!()
    };
    assert!(changed.text().contains("3.0"));
}

/// A module that someone saved with two bytes for each letter keeps its place, too, and the file is named.
#[test]
fn a_file_with_other_letters_is_named() {
    let files = [
        SHOW,
        (
            "nodes/weich.fuga",
            "(module weich)\n(defop f [(x Float)] -> Float x)",
        ),
    ];
    let folder = Folder::of("letters", &files);
    let text = "\u{feff}; Weich\r\n(module weich)\r\n(defop f [(x Float)] -> Float x)";
    // With the sign in front that says so, and without.
    for text in [text, &text[3..]] {
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        folder.write("my-nodes/weich.fuga", &bytes);
        let problem = folder.show().unwrap_err();
        assert!(problem.contains("weich.fuga: "), "{problem}");
    }
}

/// Fugator looks beside itself, and beside its folder where only there is one, as the commands have a folder of their own.
#[test]
fn the_shelves_lie_beside_the_program() {
    let within = |folder: PathBuf| SHELVES.map(|name| folder.join(name)).to_vec();
    let folder = Folder::of("beside", &[("Fugator/befehle/fugator.exe", "")]);
    let program = folder.0.join("Fugator/befehle/fugator.exe");
    let beside = |folder: &Path| within(folder.join("Fugator/befehle"));
    assert_eq!(shelves_beside(&program), beside(&folder.0));
    folder.write("nodes/a.fuga", b"");
    assert_eq!(shelves_beside(&program), beside(&folder.0));
    folder.write("Fugator/my-nodes/a.fuga", b"");
    assert_eq!(shelves_beside(&program), within(folder.0.join("Fugator")));
    folder.write("Fugator/befehle/nodes/a.fuga", b"");
    assert_eq!(shelves_beside(&program), beside(&folder.0));
}

/// Every command and the window read a program with the shelves of the program that runs.
#[test]
fn a_program_is_read_with_the_shelves() {
    let folder = Folder::of("same", &[SHOW]);
    let program = folder.0.join(SHOW.0);
    let root = || Root::Path(program.clone());
    let others = [folder.0.join("show")];
    let same = gathered_with(root(), &others, &shelves(), None, None);
    assert_eq!(gathered(root(), &others, None, None), same);
}
