//! Fonts: what stands in a file, how the pictures of a text join, and what a text looks like with the font that is
//! brought along.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use fugator::media::Media;
use fugator::typeface::{Face, Joined, Outline, Part, Run};
use fugator_media::Files;

use super::{Folder, opens};

fn file(name: &str) -> std::path::PathBuf {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files");
    files.join(name)
}

fn read(path: &Path) -> Result<Face, String> {
    let opened = opens(&Files::default(), "Font", path, &[], None)?;
    Ok(opened.medium.face().unwrap().clone())
}

fn squares() -> Face {
    read(&file("squares.ttf")).unwrap()
}

fn brought() -> Face {
    Files::default().font().unwrap()
}

/// The pictures for signs of one character each.
fn joined(of: &Face, text: &str, is_from_the_right: bool, has_fixed_digits: bool) -> Vec<Joined> {
    let signs: Vec<String> = text.chars().map(String::from).collect();
    let signs: Vec<&str> = signs.iter().map(String::as_str).collect();
    of.0.joined(&Run {
        signs: &signs,
        is_from_the_right,
        has_fixed_digits,
    })
}

/// How wide a text is, and which sign each of its pictures stands for.
fn wide(of: &Face, text: &str) -> i32 {
    joined(of, text, false, true)
        .iter()
        .map(|of| of.advance)
        .sum()
}

fn signs(of: &[Joined]) -> Vec<usize> {
    of.iter().map(|of| of.sign).collect()
}

/// The least and the greatest place of its points, each across and up.
fn edges(of: &Outline) -> [[f32; 2]; 2] {
    let mut edges = [[f32::INFINITY; 2], [f32::NEG_INFINITY; 2]];
    for contour in of.contours() {
        let ends = contour.parts.iter().map(|part| match part {
            Part::Line(end) | Part::Quadratic([_, end]) | Part::Cubic([_, _, end]) => end,
        });
        for point in ends.chain([&contour.begin]) {
            for across in 0..2 {
                edges[0][across] = edges[0][across].min(point[across]);
                edges[1][across] = edges[1][across].max(point[across]);
            }
        }
    }
    edges
}

#[test]
fn the_font_says_how_high_a_line_is_and_how_wide_its_signs_are() {
    // LETTER-09, LETTER-19, LETTER-24.
    for name in ["squares.ttf", "curves.otf"] {
        let of = read(&file(name)).unwrap();
        let measures = of.0.measures();
        assert_eq!(measures.units, 1000);
        assert_eq!([measures.above, measures.below], [700, 200]);
        assert_eq!(measures.next, 1000);
        assert_eq!(wide(&of, "oo"), 1400);
    }
}

#[test]
fn signs_side_by_side_stand_as_the_font_says() {
    // LETTER-24.
    let of = squares();
    assert_eq!(wide(&of, "ab"), wide(&of, "a") + wide(&of, "b") - 100);
    assert_eq!(wide(&of, "ba"), wide(&of, "b") + wide(&of, "a"));
    let one = joined(&of, "fi", false, true);
    assert_eq!(signs(&one), [0]);
    assert_eq!(signs(&joined(&of, "if", false, true)), [0, 1]);
    // A font has its rules for each script on its own.
    let of_two = joined(&of, "\u{5E9}\u{5DC}", true, true);
    let alone = joined(&of, "\u{5E9}", true, true)[0].advance;
    assert_eq!(of_two[1].advance, alone - 50);
}

#[test]
fn signs_from_the_right_come_from_left_to_right() {
    // LETTER-24, LETTER-25.
    let of = squares();
    let pictures = joined(&of, "\u{5E9}\u{5DC} a", true, true);
    assert_eq!(signs(&pictures), [3, 2, 1, 0]);
    let alone = joined(&of, "\u{5E9}", true, true)[0].picture;
    assert_eq!(pictures[3].picture, alone);
}

#[test]
fn digits_are_equally_wide_if_the_font_has_such_ones() {
    // LETTER-23.
    let digits = |of: &Face, is_fixed: bool| -> Vec<i32> {
        let digits = joined(of, "12", false, is_fixed);
        digits.iter().map(|of| of.advance).collect()
    };
    for of in [squares(), brought()] {
        let fixed = digits(&of, true);
        assert_eq!(fixed[0], fixed[1]);
        let natural = digits(&of, false);
        assert!(natural[0] < natural[1]);
    }
}

#[test]
fn a_font_has_what_it_has_pictures_for_without_colours_of_their_own() {
    // LETTER-04, LETTER-05.
    let of = squares();
    for sign in ["a", " ", "1", "\u{5E9}"] {
        assert!(of.0.has(sign), "{sign}");
    }
    for sign in ["c", "s", "z", "a\u{301}", "\u{2603}"] {
        assert!(!of.0.has(sign), "{sign}");
    }
    let of = brought();
    for sign in ["F", "\u{E4}", "a\u{308}", "\u{20AC}", "\u{416}", "\u{2192}"] {
        assert!(of.0.has(sign), "{sign}");
    }
    assert!(!of.0.has("\u{4E2D}"));
}

#[test]
fn a_picture_is_what_its_lines_go_around() {
    // LETTER-36.
    let of = squares();
    let outline = |of: &Face, text| of.0.outline(joined(of, text, false, true)[0].picture);
    assert_eq!(edges(&outline(&of, "a")), [[100.0, 0.0], [600.0, 500.0]]);
    assert!(outline(&of, " ").contours().is_empty());
    let quadratic = outline(&of, "o");
    let cubic = outline(&read(&file("curves.otf")).unwrap(), "o");
    for (round, is_so) in [(&quadratic, false), (&cubic, true)] {
        assert_eq!(edges(round), [[100.0, 0.0], [600.0, 500.0]]);
        let parts = &round.contours()[0].parts;
        assert_eq!(parts.len(), 4);
        let is_cubic = |part: &Part| matches!(part, Part::Cubic(_));
        assert!(parts.iter().all(|part| is_cubic(part) == is_so));
    }
}

/// ZS-10, ADR-0179: how wide the pictures of a font are and what they look like is the same on every system, to the bit.
#[test]
fn the_pictures_have_the_same_bits_everywhere() {
    let mut sums = Vec::new();
    for of in [brought(), squares(), read(&file("curves.otf")).unwrap()] {
        // FNV-1a.
        let mut sum = 0xCBF2_9CE4_8422_2325_u64;
        let mut takes = |of: u32| {
            for byte in of.to_le_bytes() {
                sum = (sum ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
            }
        };
        for c in ('!'..'\u{530}').chain('\u{2000}'..'\u{2C00}') {
            let sign = c.to_string();
            if !of.0.has(&sign) {
                continue;
            }
            for picture in joined(&of, &sign, false, true) {
                takes(picture.advance as u32);
                let outline = of.0.outline(picture.picture);
                for contour in outline.contours() {
                    let parts = contour.parts.iter().flat_map(|part| match part {
                        Part::Line(end) => vec![*end],
                        Part::Quadratic(points) => points.to_vec(),
                        Part::Cubic(points) => points.to_vec(),
                    });
                    let points = [contour.begin].into_iter().chain(parts);
                    points.flatten().for_each(|x| takes(x.to_bits()));
                }
            }
        }
        sums.push(sum);
    }
    let as_ever = [
        0x6F7F_A9D2_D69F_E0E4,
        0xA32A_E0AE_FDE0_2AD2,
        0xEDFF_40E2_2DFB_109D,
    ];
    assert_eq!(sums, as_ever);
}

#[test]
fn the_picture_for_a_missing_sign_is_an_empty_box() {
    // LETTER-04.
    let of = brought();
    let (picture, wide) = of.0.missing();
    let outline = of.0.outline(picture);
    assert_eq!(outline.contours().len(), 2);
    assert!(outline.contours().iter().all(|of| of.parts.len() == 4));
    let [[left, low], [right, high]] = edges(&outline);
    assert!(0.0 < left && right < wide as f32 && low < high);
}

#[test]
fn two_fonts_are_the_same_where_their_files_are() {
    let folder = Folder::new();
    let copy = folder.0.join("a.ttf");
    fs::copy(file("squares.ttf"), &copy).unwrap();
    assert!(read(&copy).unwrap() == squares());
    assert!(squares() != read(&file("curves.otf")).unwrap());
    assert!(squares() != brought());
}

#[test]
fn a_broken_file_is_no_font_or_one_that_answers() {
    // LETTER-03.
    let folder = Folder::new();
    let path = folder.0.join("a.ttf");
    let mut broken = 0;
    for name in ["squares.ttf", "curves.otf"] {
        let whole = fs::read(file(name)).unwrap();
        for k in 0..whole.len() {
            let mut bytes = whole.clone();
            match k % 3 {
                0 => bytes.truncate(k),
                1 => bytes[k] ^= 0xFF,
                _ => bytes[k] = bytes[k].wrapping_add(1),
            }
            fs::write(&path, &bytes).unwrap();
            let Ok(of) = read(&path) else {
                broken += 1;
                continue;
            };
            let run = joined(&of, "abo fi12\u{5E9}", false, true);
            assert!(run.iter().all(|of| of.sign < 9));
            for sign in ["a", "c", "s", "o"] {
                of.0.has(sign);
            }
            for picture in run.iter().map(|of| of.picture).chain([of.0.missing().0]) {
                of.0.outline(picture);
            }
        }
    }
    assert!(broken > 0);
}

fn fugator(folder: &Folder, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator-media"));
    command.args(args).args(["--size", "96x64"]);
    command.current_dir(&folder.0).stdin(Stdio::null());
    let done = command.output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
    done
}

/// The picture of the last of these ticks of a program in this folder, and what the engine says.
fn plays(folder: &Folder, program: &str, ticks: u32) -> (Vec<u8>, String) {
    fs::write(folder.0.join("show.fuga"), program).unwrap();
    let count = ticks.to_string();
    let args = ["play", "show.fuga", "--pictures", "out", "--ticks", &count];
    let played = fugator(folder, &args);
    let said = String::from_utf8_lossy(&played.stderr).into_owned();
    let picture = folder.0.join(format!("out/{ticks:06}.png"));
    (fs::read(picture).unwrap(), said)
}

#[test]
fn a_text_stands_in_the_font_that_it_names_else_in_the_one_brought_along() {
    // LETTER-02, LETTER-03.
    let folder = Folder::new();
    fs::copy(file("squares.ttf"), folder.0.join("squares.ttf")).unwrap();
    fs::write(folder.0.join("none.ttf"), "no font").unwrap();
    let with = |name: &str| {
        let text = "(text \"ab\" :font schrift :size 0.8)";
        plays(
            &folder,
            &format!("(Font schrift :file \"{name}\")\n{text}"),
            30,
        )
    };
    let (bare, _) = plays(&folder, "(text \"ab\" :size 0.8)", 30);
    let (named, _) = with("squares.ttf");
    assert!(named != bare);
    for name in ["none.ttf", "missing.ttf"] {
        let (other, said) = with(name);
        assert!(other == bare, "{name}");
        assert!(said.contains("schrift"), "{said}");
    }
}

#[test]
fn a_recording_gives_the_same_while_the_font_is_there() {
    // ZS-10: it says only that a font was there, and the file which one.
    let folder = Folder::new();
    fs::copy(file("squares.ttf"), folder.0.join("squares.ttf")).unwrap();
    let program = "(Font schrift :file \"squares.ttf\")\n\
        (let [n (+ (prev n 0) 1)] (extent (layout \"ab\" :font schrift :size (float n))))";
    fs::write(folder.0.join("show.fuga"), program).unwrap();
    let ticks = |of: &Output| -> Vec<String> {
        let text = String::from_utf8_lossy(&of.stdout);
        let ticks = text.lines().filter(|line| line.starts_with("tick"));
        ticks.map(String::from).collect()
    };
    let args = [
        "play",
        "show.fuga",
        "--ticks",
        "30",
        "--record",
        "evening.fuga",
    ];
    let played = ticks(&fugator(&folder, &args));
    assert_eq!(played.len(), 30);
    let args = ["run", "evening.fuga", "--ticks", "30"];
    let again = || ticks(&fugator(&folder, &args));
    assert_eq!(again(), played);
    fs::remove_file(folder.0.join("squares.ttf")).unwrap();
    assert!(again() != played);
}
