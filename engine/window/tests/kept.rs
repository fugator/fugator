//! What the window keeps for the next time, in a folder of the tests.

use std::path::PathBuf;

use egui::Context;
use fugator_window::areas::Areas;
use fugator_window::kept::{Kept, on_this_computer};

const MOVED: &str =
    "(above 0.6 (tabs 1 picture mapping) 0.4 (tabs 1 controls graph text versions cues log))";

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

/// The next window finds what the one before has kept, and nothing where the areas lie as at first again.
#[test]
fn the_next_window_finds_the_areas() {
    let file = folder("kept").join("fugator").join("areas.txt");
    let context = Context::default();
    let mut kept = Kept::of(Some(file.clone()));
    assert_eq!(kept.areas().text(), None);
    // Nothing is written as long as nothing was moved.
    kept.keep(&Areas::default(), &context);
    assert!(!file.exists());
    kept.keep(&Areas::read(MOVED).unwrap(), &context);
    let mut next = Kept::of(Some(file.clone()));
    assert_eq!(next.areas().text().as_deref(), Some(MOVED));
    next.keep(&Areas::default(), &context);
    assert!(!file.exists());
}

/// A window before this one had no mapping: that comes under a tab behind the picture, wherever one has put this.
#[test]
fn the_mapping_comes_behind_the_picture() {
    let before = MOVED.replace(" mapping", "");
    let areas = Areas::read(&before).unwrap();
    assert_eq!(areas.text().as_deref(), Some(MOVED));
}

/// A window before this one had no log. It lies behind the Controls then, and all else where it was.
#[test]
fn the_log_comes_behind_the_controls() {
    let before = MOVED.replace(" log", "");
    let read = Areas::read(&before).unwrap().text();
    assert_eq!(read.as_deref(), Some(MOVED));
}

/// A window before this one had no cues. They lie behind the Controls, too, and before the log.
#[test]
fn the_cues_come_behind_the_controls() {
    for gone in [" cues", " cues log"] {
        let read = Areas::read(&MOVED.replace(gone, "")).unwrap().text();
        let read = read.unwrap();
        let others = |of: &str| of.replace(" cues", "").replace(" log", "");
        assert_eq!(others(&read), others(MOVED));
        assert!(
            read.contains("controls graph text") && read.contains("cues") && read.contains("log")
        );
    }
}

/// A window before this one had no versions of the program. They lie behind the Controls, too, as the last ones.
#[test]
fn the_versions_come_behind_the_controls() {
    let before = MOVED.replace(" versions", "");
    let read = Areas::read(&before).unwrap().text();
    assert_eq!(read, Some(before.replace(" log", " log versions")));
}

/// A file that nobody can read, and a computer without a place for it, give the areas as at first.
#[test]
fn a_window_opens_without_it() {
    let folder = folder("not-kept");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("areas.txt");
    let later = b"(beside 1 (tabs 1 picture graph) 1 (tabs 1 controls) 1 (tabs 1 later))";
    for unknown in [&b"(above 0.6 (tabs"[..], b"\xff\xfe", b"", later] {
        std::fs::write(&file, unknown).unwrap();
        let mut kept = Kept::of(Some(file.clone()));
        assert_eq!(kept.areas().text(), None);
        // A later version may understand it, so it stays there as long as nothing is moved.
        kept.keep(&Areas::default(), &Context::default());
        assert_eq!(std::fs::read(&file).unwrap(), unknown);
        kept.keep(&Areas::read(MOVED).unwrap(), &Context::default());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), MOVED);
    }
    // Neither can this one be written: a folder is no file.
    for no_file in [None, Some(folder)] {
        let mut kept = Kept::of(no_file);
        assert_eq!(kept.areas().text(), None);
        kept.keep(&Areas::read(MOVED).unwrap(), &Context::default());
    }
}

/// Every system says where the settings of programs lie, and the window has a folder of its own there.
#[test]
fn it_lies_among_the_settings() {
    if let Some(file) = on_this_computer() {
        assert!(file.is_absolute() && file.ends_with("fugator/areas.txt"));
    }
}
