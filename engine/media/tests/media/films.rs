//! Films: `tests/files/README.md` says how those here were made. The grey of a picture says its number, and its upper left
//! quarter is white.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fugator::media::{Media, Opened, Opening, Show};
use fugator::medium::{AsItCame, Fit, Inside, Onto};
use fugator_media::Files;

use super::{Folder, inside, number_of, opens, soon, stands};

const SIZE: [u32; 2] = [64, 48];
const ONTO: Onto = Onto {
    size: SIZE,
    fit: Fit::Contain,
};
/// The units of show time in a second.
const SECOND: i64 = 254_016_000_000;

fn file(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    folder.join("tests/files").join(name)
}

fn film(name: &str) -> Opened {
    opens(&Files::default(), "Video", &file(name), &[], None).unwrap()
}

/// Which picture of the film stands there, as its grey says it.
fn seen(of: &dyn Inside, number: usize, onto: Onto) -> Option<usize> {
    let stands = stands(of, number, onto)?;
    let placed = of.placed(stands, onto).expect("it stands");
    let [width, height] = onto.size;
    let [_, green, _, opacity] = placed.texel(width - 2, height - 2);
    let brightness = number_of(green / opacity) / 255.0 * 219.0 + 16.0;
    Some(((brightness - 20.0) / 4.0).round() as usize)
}

/// Asks for a picture until it stands.
fn comes(of: &dyn Inside, number: usize, picture: usize) {
    soon(|| (seen(of, number, ONTO)? == picture).then_some(()));
}

#[test]
fn each_picture_of_a_film_comes_in_its_turn() {
    for (name, count) in [
        ("steady.mp4", 50),
        ("blocks.mov", 12),
        ("differences.mov", 12),
        ("opacity.mov", 12),
    ] {
        let film = film(name);
        assert_eq!(film.medium.size(), SIZE);
        assert_eq!(film.medium.duration(), count as i64 * SECOND / 25, "{name}");
        let inside = inside(&film);
        // The first one is there at once.
        assert_eq!(seen(&*inside, 0, ONTO), Some(0), "{name}");
        for number in 0..count {
            comes(&*inside, number, number);
        }
        assert!(inside.unreadable().is_empty());
    }
}

/// A device makes the texels itself of what a film holds, but where its file turns the picture.
#[test]
fn a_device_gets_a_picture_as_its_film_holds_it() {
    for (name, holds) in [
        ("steady.mp4", Some("planes")),
        ("blocks.mov", Some("blocks")),
        ("turned.mp4", None),
    ] {
        let film = film(name);
        let onto = Onto {
            size: film.medium.size(),
            ..ONTO
        };
        let placed = inside(&film).placed(0, onto);
        let placed = placed.expect("the first one is there");
        let packed = placed.packed().map(|packed| match packed.picture {
            AsItCame::InBlocks(_) => "blocks",
            AsItCame::InPlanes(_) => "planes",
        });
        assert_eq!(packed, holds, "{name}");
    }
}

#[test]
fn until_a_picture_is_unpacked_the_last_one_stands() {
    let inside = inside(&film("steady.mp4"));
    comes(&*inside, 3, 3);
    for number in [40, 5, 23, 49, 0] {
        let before = stands(&*inside, number, ONTO).unwrap();
        let mut all = vec![before];
        soon(|| {
            let stands = stands(&*inside, number, ONTO).unwrap();
            all.push(stands);
            (stands == number).then_some(())
        });
        all.dedup();
        assert!(all.len() <= 2, "{all:?}");
        comes(&*inside, number, number);
    }
}

#[test]
fn a_film_goes_backwards_too() {
    for name in ["steady.mp4", "blocks.mov"] {
        let film = film(name);
        let count = (film.medium.duration() * 25 / SECOND) as usize;
        let inside = inside(&film);
        for number in (0..count).rev() {
            comes(&*inside, number, number);
        }
    }
}

#[test]
fn a_program_shows_two_places_of_a_film_at_once() {
    let inside = inside(&film("steady.mp4"));
    for number in 0..10 {
        let mut all = [number, number + 30].map(|number| (number, false));
        soon(|| {
            for (number, is_there) in &mut all {
                *is_there |= seen(&*inside, *number, ONTO) == Some(*number);
            }
            all.iter().all(|of| of.1).then_some(())
        });
    }
}

#[test]
fn a_film_that_begins_again_has_its_first_picture_ready() {
    let inside = film_of(&Files::default(), "a", true, None);
    comes(&*inside, 48, 48);
    comes(&*inside, 49, 49);
    // As long as the last one stands, those behind it are unpacked.
    soon(|| {
        assert_eq!(seen(&*inside, 49, ONTO), Some(49));
        let is_there = |number| inside.placed(number, ONTO).is_some();
        (0..3).all(is_there).then_some(())
    });
    for number in 0..3 {
        assert_eq!(seen(&*inside, number, ONTO), Some(number));
    }
}

/// Opens a film of a source with this name.
fn film_of(files: &Files, source: &str, loops: bool, show: Option<&Show>) -> Arc<dyn Inside> {
    let path = file("steady.mp4");
    let film = files.opens(&Opening {
        kind: "Video",
        source,
        path: &path,
        lies: &(Arc::new(path.clone()) as _),
        files: &[],
        size: Some(SIZE),
        fit: Fit::Contain,
        loops,
        show,
        is_again: source == AGAIN,
    });
    inside(&film.unwrap())
}

/// A source whose file comes anew while the program plays.
const AGAIN: &str = "again";

/// A program can show a film by the clock and at a time that it says, also one after the other. A new file under it goes on
/// as the one before it went last: elsewhere the program has not shown it, and the picture there would flash up.
#[test]
fn a_film_that_comes_anew_goes_on_as_the_one_before_it() {
    let show = Show::default();
    show.begins(Instant::now() - Duration::from_millis(1000));
    let files = Files::default();
    let by_the_clock = |of: &Arc<dyn Inside>| {
        let there = (25..40).filter(|&number| of.placed(number, ONTO).is_some());
        assert!(there.count() > 0);
    };
    // The one before is gone, and then it was read by the clock.
    let first = film_of(&files, AGAIN, false, Some(&show));
    by_the_clock(&first);
    let number = || (show.time(Instant::now()).unwrap().as_secs_f64() * 25.0) as usize;
    soon(|| (seen(&*first, number(), ONTO)? >= 25).then_some(()));
    let second = film_of(&files, AGAIN, false, Some(&show));
    by_the_clock(&second);
    // It was read at another time, and so it stays there.
    comes(&*second, 5, 5);
    let third = film_of(&files, AGAIN, false, Some(&show));
    assert_eq!(stands(&*third, 49, ONTO), Some(5));
}

/// MEDIA-02: a film that comes into a show that has begun long ago stands in its first tick where the show is, also where
/// another source shows the same file elsewhere, and so one begins there that is read from its begin.
#[test]
fn a_film_that_comes_later_is_there_at_once() {
    for (now, loops, number) in [(1000, false, 25), (3000, true, 25), (90_000, false, 49)] {
        let files = Files::default();
        let other = film_of(&files, "a", loops, None);
        comes(&*other, 10, 10);
        let show = Show::default();
        show.begins(Instant::now() - Duration::from_millis(now));
        let inside = film_of(&files, "b", loops, Some(&show));
        // Reading it takes some time too, and the show goes on meanwhile.
        let there = seen(&*inside, number, ONTO).unwrap();
        assert!((number..number + 5).contains(&there), "{there}");
        assert_eq!(seen(&*inside, 0, ONTO), Some(0));
        // A source without a clock has shown nothing yet, and once it is read anew it goes on where it was.
        let inside = film_of(&files, "c", loops, None);
        assert_eq!(stands(&*inside, 40, ONTO), None);
        let again = film_of(&files, "a", loops, None);
        assert_eq!(stands(&*again, 40, ONTO), Some(10));
    }
}

#[test]
fn a_film_is_turned_as_it_says() {
    let film = film("turned.mp4");
    assert_eq!(film.medium.size(), [48, 64]);
    let onto = Onto {
        size: [48, 64],
        fit: Fit::Contain,
    };
    let inside = inside(&film);
    assert_eq!(seen(&*inside, 0, onto), Some(0));
    let placed = inside.placed(0, onto).unwrap();
    let green = |x, y| placed.texel(x, y)[1];
    // The white quarter goes from the upper left to the upper right.
    assert!(green(46, 1) > 0.95, "{}", green(46, 1));
    for (x, y) in [(1, 1), (1, 62), (46, 62)] {
        assert!(green(x, y) < 0.01, "{}", green(x, y));
    }
}

#[test]
fn a_film_that_is_cut_begins_where_it_is_cut() {
    let film = film("cut.mp4");
    // Its first 0.8 s are not shown.
    assert_eq!(film.medium.duration(), SECOND * 6 / 5);
    let inside = inside(&film);
    assert_eq!(seen(&*inside, 0, ONTO), Some(20));
    for number in 0..30 {
        comes(&*inside, number, number + 20);
    }
}

#[test]
fn a_film_whose_pictures_last_differently_long_keeps_its_times() {
    let film = film("uneven.mp4");
    assert_eq!(film.medium.duration(), 2 * SECOND);
    let inside = inside(&film);
    // Of the fifty pictures every fifth is missing, from the third on, and the one before it stands instead.
    for time in 0..50 {
        let picture = if time % 5 == 2 { time - 1 } else { time };
        // The engine asks by a grid of 240 in a second.
        let number = time * 240 / 25 + 5;
        comes(&*inside, number, picture);
        // It is one picture as long as it stands.
        let first = inside.first_number(number);
        assert!(first <= picture * 240 / 25 + 1, "{first} for {picture}");
    }
}

#[test]
fn the_opacity_of_a_film_counts() {
    let inside = inside(&film("opacity.mov"));
    stands(&*inside, 0, ONTO);
    let placed = inside.placed(0, ONTO).unwrap();
    assert_eq!(placed.texel(1, 1)[3], 1.0);
    let [red, _, _, opacity] = placed.texel(1, 46);
    assert!((opacity - 128.0 / 255.0).abs() < 0.01, "{opacity}");
    assert!(red < opacity);
}

#[test]
fn what_is_not_read_is_refused_with_a_reason() {
    let folder = Folder::new();
    let whole = fs::read(file("steady.mp4")).unwrap();
    let path = folder.0.join("film.mp4");
    let refused = |bytes: &[u8]| {
        fs::write(&path, bytes).unwrap();
        opens(&Files::default(), "Video", &path, &[], None).unwrap_err()
    };
    // What the file says of itself stands at its end.
    let with = |from: &[u8; 4], to: &[u8; 4]| {
        let mut bytes = whole.clone();
        let at = bytes.windows(4).rposition(|of| of == from).unwrap();
        bytes[at..at + 4].copy_from_slice(to);
        bytes
    };
    let problem = refused(&with(b"avc1", b"hvc1"));
    assert_eq!(problem, "its pictures are HEVC (H.265), which is not read");
    assert_eq!(refused(&whole[..whole.len() / 2]), "the file breaks off");
    assert_eq!(
        refused(b"a text, and not a film"),
        "it is no MP4 and no MOV"
    );
    assert_eq!(
        refused(&with(b"vide", b"soun")),
        "it has no pictures, only sound"
    );
    // One that says of itself that it has more pictures than bytes is not believed.
    let mut bytes = fs::read(file("blocks.mov")).unwrap();
    let at = bytes.windows(4).rposition(|of| of == b"stsz").unwrap() + 12;
    bytes[at..at + 4].copy_from_slice(&(1u32 << 24).to_be_bytes());
    assert_eq!(refused(&bytes), "what the file says of itself is broken");
    // Whatever is broken in what a file says of itself, it is refused or read, and nothing breaks off.
    let movie = whole.windows(4).position(|of| of == b"moov").unwrap();
    for at in (movie..whole.len()).step_by(3) {
        let mut bytes = whole.clone();
        bytes[at] ^= 0xff;
        fs::write(&path, &bytes).unwrap();
        let _ = opens(&Files::default(), "Video", &path, &[], Some([4, 4]));
    }
}

#[test]
fn a_film_goes_on_behind_a_broken_picture() {
    let folder = Folder::new();
    let path = folder.0.join("film.mov");
    let mut bytes = fs::read(file("blocks.mov")).unwrap();
    // The pictures are of one length here: 8 bytes before the blocks, and 8 for each of 16 x 12 blocks.
    let begin = bytes.windows(4).position(|of| of == b"mdat").unwrap() + 4;
    let long = 8 + 8 * 16 * 12;
    bytes[begin + 5 * long + 3] = 0;
    fs::write(&path, &bytes).unwrap();
    let film = opens(&Files::default(), "Video", &path, &[], None).unwrap();
    let inside: Arc<dyn Inside> = inside(&film);
    for number in [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11] {
        comes(&*inside, number, number);
    }
    let told = inside.unreadable();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, 5);
    // The one before it stands in its place.
    comes(&*inside, 4, 4);
    assert_eq!(seen(&*inside, 5, ONTO), Some(4));
}

#[test]
fn a_film_whose_file_is_replaced_goes_on_where_it_stands() {
    let folder = Folder::new();
    let path = folder.0.join("film.mp4");
    fs::copy(file("steady.mp4"), &path).unwrap();
    let files = Files::default();
    let before = opens(&files, "Video", &path, &[], None).unwrap();
    comes(&*inside(&before), 30, 30);
    // The other one has pictures of another length, and begins with the picture 20.
    fs::copy(file("cut.mp4"), &path).unwrap();
    let after = opens(&files, "Video", &path, &[], None).unwrap();
    assert_eq!(seen(&*inside(&after), 29, ONTO), Some(49));
    fs::copy(file("uneven.mp4"), &path).unwrap();
    let last = opens(&files, "Video", &path, &[], None).unwrap();
    assert_eq!(seen(&*inside(&last), 29 * 240 / 25 + 5, ONTO), Some(29));
}
