//! Single pictures and folders of pictures: what is there, when it is, and what is told of files that no one can read.

use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use fugator::media::{Lies, Media, Opened, Opening};
use fugator::medium::{Fit, Inside, Onto};
use fugator_media::Files;
use image::{ExtendedColorType, ImageFormat};

use super::{Folder, inside, number_of, opens, soon, stands};

impl Folder {
    /// Writes a picture of one grey.
    fn grey(&self, name: &str, grey: u8, [width, height]: [u32; 2]) {
        let texels = vec![grey; (width * height) as usize];
        let format = ImageFormat::from_path(name).unwrap();
        let path = self.0.join(name);
        let kind = ExtendedColorType::L8;
        image::save_buffer_with_format(path, &texels, width, height, kind, format).unwrap();
    }

    /// Reads it as an `Images`. A number is the place among these names.
    fn opens(&self, of: &Files, names: &[&str], size: Option<[u32; 2]>) -> Opened {
        let files: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        opens(of, "Images", &self.0, &files, size).unwrap()
    }
}

const SMALL: Onto = Onto {
    size: [4, 4],
    fit: Fit::Contain,
};

/// The grey of the picture that stands there, as the number of its file.
fn grey(of: &dyn Inside, number: usize, onto: Onto) -> Option<u8> {
    let stands = stands(of, number, onto)?;
    let texel = of
        .placed(stands, onto)?
        .texel(onto.size[0] / 2, onto.size[1] / 2);
    Some(number_of(texel[1]).round() as u8)
}

#[test]
fn a_picture_is_there_at_once_on_every_raster() {
    let folder = Folder::new();
    for name in ["a.png", "a.jpg", "a.webp"] {
        folder.grey(name, 77, [30, 20]);
        let files = Files::default();
        let opened = opens(&files, "Image", &folder.0.join(name), &[], Some([4, 4])).unwrap();
        assert_eq!(opened.medium.size(), [30, 20]);
        let inside = inside(&opened);
        assert_eq!(grey(&*inside, 1, SMALL), Some(77), "{name}");
        // It is wider than the raster, so its lower and its upper edge are transparent.
        assert_eq!(inside.placed(1, SMALL).unwrap().texel(0, 0), [0.0; 4]);
        for side in 5..15 {
            let onto = Onto {
                size: [side; 2],
                fit: Fit::Cover,
            };
            assert_eq!(grey(&*inside, 1, onto), Some(77));
        }
        let original = opens(&files, "Image", &folder.0.join(name), &[], None).unwrap();
        let onto = Onto {
            size: [30, 20],
            fit: Fit::Contain,
        };
        let placed = original.medium.inside().unwrap().placed(1, onto).unwrap();
        assert_eq!(placed.texel(0, 0)[3], 1.0);
    }
}

#[test]
fn what_is_no_picture_is_refused() {
    let folder = Folder::new();
    let path = folder.0.join("a.png");
    let files = Files::default();
    assert!(opens(&files, "Image", &path, &[], None).is_err());
    fs::write(&path, "a text").unwrap();
    let problem = opens(&files, "Image", &path, &[], None).unwrap_err();
    assert_eq!(problem, "it is no PNG, no JPEG and no WebP");
}

#[test]
fn the_pictures_beside_the_shown_one_are_ready() {
    let folder = Folder::new();
    let names: Vec<String> = (0..9).map(|k| format!("{k}.png")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for (name, k) in names.iter().zip(1..) {
        folder.grey(name, k * 20, [8, 8]);
    }
    let files = Files::default();
    let opened = folder.opens(&files, &names, Some([4, 4]));
    assert_eq!(opened.medium.count(), 9);
    let inside = inside(&opened);
    // The first one, and those beside it: the second and the last.
    for number in [0, 1, 8] {
        let stands = grey(&*inside, number, SMALL);
        assert_eq!(stands, Some(number as u8 * 20 + 20));
    }
    // Others come when the program reads them.
    assert_eq!(soon(|| grey(&*inside, 4, SMALL)), 100);
    let is_there = |number| inside.placed(number, SMALL).is_some();
    soon(|| {
        assert_eq!(grey(&*inside, 4, SMALL), Some(100));
        [3, 5].into_iter().all(is_there).then_some(())
    });
    for number in [3, 5] {
        assert_eq!(grey(&*inside, number, SMALL), Some(number as u8 * 20 + 20));
    }
}

#[test]
fn a_file_that_no_one_can_read_does_not_count() {
    let folder = Folder::new();
    folder.grey("b.png", 40, [8, 8]);
    folder.grey("d.png", 80, [8, 8]);
    // One that is none, and one that breaks off, which turns out only when it is unpacked.
    fs::write(folder.0.join("a.png"), "a text").unwrap();
    folder.grey("c.jpg", 60, [64, 64]);
    let whole = fs::read(folder.0.join("c.jpg")).unwrap();
    fs::write(folder.0.join("c.jpg"), &whole[..whole.len() - 20]).unwrap();
    let files = Files::default();
    let names = ["a.png", "b.png", "c.jpg", "d.png"];
    let opened = folder.opens(&files, &names, Some([4, 4]));
    let told: Vec<&str> = opened.unreadable.iter().map(|of| of.0.as_str()).collect();
    assert_eq!(told, ["a.png", "c.jpg"]);
    assert_eq!(opened.unreadable[1].1, "the file breaks off");
    assert_eq!(opened.medium.count(), 2);
    let inside = inside(&opened);
    // The numbers stay those of the files.
    assert_eq!(grey(&*inside, 1, SMALL), Some(40));
    assert_eq!(grey(&*inside, 3, SMALL), Some(80));
    assert_eq!(stands(&*inside, 2, SMALL), None);
    // When a file comes, it is known already.
    folder.grey("e.png", 100, [8, 8]);
    let names = ["a.png", "b.png", "c.jpg", "d.png", "e.png"];
    let opened = folder.opens(&files, &names, Some([4, 4]));
    let told: Vec<&str> = opened.unreadable.iter().map(|of| of.0.as_str()).collect();
    assert_eq!(told, ["a.png", "c.jpg"]);
}

#[test]
fn a_file_far_from_the_shown_one_is_told_when_it_is_read() {
    let folder = Folder::new();
    let names = ["a.png", "b.png", "c.png", "d.jpg", "e.png", "f.png"];
    for name in names {
        folder.grey(name, 50, [64, 64]);
    }
    let path = folder.0.join("d.jpg");
    let whole = fs::read(&path).unwrap();
    fs::write(&path, &whole[..whole.len() - 20]).unwrap();
    let opened = folder.opens(&Files::default(), &names, Some([4, 4]));
    assert!(opened.unreadable.is_empty());
    let inside = inside(&opened);
    assert!(inside.unreadable().is_empty());
    let told = soon(|| {
        // It is beside this one.
        stands(&*inside, 2, SMALL);
        Some(inside.unreadable()).filter(|all| !all.is_empty())
    });
    assert_eq!(told, [(3, "the file breaks off".to_string())]);
    assert!(inside.unreadable().is_empty());
}

#[test]
fn the_shown_picture_goes_on_when_the_folder_changes() {
    let folder = Folder::new();
    let names: Vec<String> = (0..9).map(|k| format!("{k}.png")).collect();
    let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
    for (name, k) in names.iter().zip(1..) {
        folder.grey(name, k * 20, [8, 8]);
    }
    let files = Files::default();
    let before = folder.opens(&files, &names, Some([4, 4]));
    let shown = inside(&before);
    soon(|| grey(&*shown, 5, SMALL));
    // One comes before it, so its number is another one, and one beside it has changed.
    folder.grey("00.png", 10, [8, 8]);
    names.insert(0, "00.png");
    folder.grey("4.png", 33, [9, 9]);
    let after = folder.opens(&files, &names, Some([4, 4]));
    drop((before, shown));
    let inside = inside(&after);
    assert_eq!(grey(&*inside, 6, SMALL), Some(120));
    assert_eq!(grey(&*inside, 5, SMALL), Some(33));
    assert_eq!(inside.size_of(5), Some([9, 9]));
}

#[test]
fn each_picture_can_be_as_large_as_in_its_file() {
    let folder = Folder::new();
    folder.grey("a.png", 40, [8, 6]);
    folder.grey("b.png", 80, [5, 9]);
    let opened = folder.opens(&Files::default(), &["a.png", "b.png"], None);
    let inside = inside(&opened);
    for (number, size) in [[8, 6], [5, 9]].into_iter().enumerate() {
        assert_eq!(inside.size_of(number), Some(size));
        let onto = Onto {
            size,
            fit: Fit::Contain,
        };
        let expected = Some(number as u8 * 40 + 40);
        assert_eq!(grey(&*inside, number, onto), expected);
    }
}

#[test]
fn slow_ticks_find_the_pictures_of_a_folder_ready() {
    let folder = Folder::new();
    let names = ["0.png", "1.png", "2.png", "3.png", "4.png", "5.png"];
    for (name, k) in names.iter().zip(1..) {
        folder.grey(name, k * 10, [8, 8]);
    }
    let opened = folder.opens(&Files::default(), &names, Some([4, 4]));
    let inside = inside(&opened);
    let seen = |_| {
        // Two pictures in one tick, of which neither stands beside the other.
        let seen = [1, 4].map(|number| grey(&*inside, number, SMALL));
        let is_there = |number| inside.placed(number, SMALL).is_some();
        soon(|| [1, 4].into_iter().all(is_there).then_some(()));
        // Longer than a picture is kept that no one reads.
        std::thread::sleep(Duration::from_millis(600));
        seen
    };
    let seen: Vec<_> = (0..4).map(seen).collect();
    assert_eq!(seen[2..], [[Some(20), Some(50)]; 2]);
}

#[test]
fn pictures_that_the_program_does_not_read_any_more_go() {
    let folder = Folder::new();
    let names: Vec<String> = (0..12).map(|k| format!("{k:02}.png")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for name in &names {
        folder.grey(name, 50, [8, 8]);
    }
    let opened = folder.opens(&Files::default(), &names, Some([4, 4]));
    let inside = inside(&opened);
    // A break before, and one behind it: neither is taken for slow ticks.
    stands(&*inside, 0, SMALL);
    std::thread::sleep(Duration::from_secs(1));
    (1..=8).for_each(|number| assert_eq!(soon(|| grey(&*inside, number, SMALL)), 50));
    let is_there = |number: &usize| inside.placed(*number, SMALL).is_some();
    // The one that the program read last stays with those beside it, as the program may go on there.
    let stays = || {
        inside.ticks();
        (0..12).filter(is_there).collect::<Vec<_>>() == [7, 8, 9]
    };
    soon(|| stays().then_some(()));
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(20));
        assert!(stays());
    }
    assert_eq!(grey(&*inside, 8, SMALL), Some(50));
}

/// A folder that is out of reach from some time on.
#[derive(Debug)]
struct Closes(PathBuf, AtomicBool);

impl Lies for Closes {
    fn opens(&self, name: Option<&str>) -> io::Result<File> {
        match self.1.load(Ordering::Relaxed) {
            true => Err(io::ErrorKind::NotFound.into()),
            false => self.0.opens(name),
        }
    }

    fn beside(&self, name: &str) -> io::Result<File> {
        self.0.beside(name)
    }
}

#[test]
fn a_file_is_opened_only_as_long_as_it_is_in_reach() {
    let folder = Folder::new();
    let files: Vec<String> = (0..9).map(|k| format!("{k}.png")).collect();
    for name in &files {
        folder.grey(name, 50, [8, 8]);
    }
    let closes = Arc::new(Closes(folder.0.clone(), AtomicBool::new(false)));
    let lies: Arc<dyn Lies> = Arc::clone(&closes) as _;
    let opened = Files::default().opens(&Opening {
        kind: "Images",
        source: "a",
        path: &folder.0,
        lies: &lies,
        files: &files,
        size: Some([4, 4]),
        fit: Fit::Contain,
        loops: false,
        show: None,
        is_again: false,
    });
    let inside = inside(&opened.unwrap());
    closes.1.store(true, Ordering::Relaxed);
    let told = soon(|| {
        assert_eq!(grey(&*inside, 4, SMALL), None);
        Some(inside.unreadable()).filter(|all| !all.is_empty())
    });
    assert!((3..=5).contains(&told[0].0), "{told:?}");
}

#[test]
fn an_empty_folder_is_a_folder() {
    let folder = Folder::new();
    let opened = folder.opens(&Files::default(), &[], Some([4, 4]));
    assert_eq!(opened.medium.count(), 0);
    assert_eq!(stands(&*inside(&opened), 0, SMALL), None);
}
