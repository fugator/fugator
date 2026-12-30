//! Relations between texts that are set in fonts made here (AGENTS.md rule 30). What the test font gives is judged by the
//! comparison with the model; what a file with a font gives, `media/` tests.

use std::ops::ControlFlow;
use std::sync::Arc;

use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kernel, Outside, Refusal};
use fugator::lettering::{Layout, Sign};
use fugator::typeface::{Contour, Face, Faces, Joined, Measures, Outline, Part, Run, Typeface};
use fugator::{Outcome, Program, Recording, Size, Texels, Value, run, run_each};

/// The number of the picture for a sign that a font does not have, and that of a narrow 1.
const MISSING: u32 = 0;
const NARROW: u32 = 1;

/// A font that gives each sign a picture of its own.
#[derive(Debug)]
struct Made {
    number: u64,
    /// The signs that it does not have.
    lacks: &'static str,
    /// How much nearer to an `a` a `v` stands, in tenths of the size.
    nearer: i32,
    /// Whether several `-` and a `>` behind them are one arrow, two sizes longer than all of them.
    has_arrows: bool,
    /// What one sees of each sign.
    looks: fn() -> Outline,
}

fn made(number: u64) -> Made {
    Made {
        number,
        lacks: "",
        nearer: 0,
        has_arrows: false,
        looks: || a_box(10.0),
    }
}

fn face(of: Made) -> Face {
    Face(Arc::new(of))
}

/// The box of the test font (LETTER-24): as high as the size, a fifth of it below the line.
fn a_box(wide: f32) -> Outline {
    around(&[[0.0, -2.0], [wide, -2.0], [wide, 8.0], [0.0, 8.0]])
}

fn around(corners: &[[f32; 2]]) -> Outline {
    let lines = corners[1..].iter().chain(&corners[..1]);
    Outline::new(vec![Contour {
        begin: corners[0],
        parts: lines.map(|&corner| Part::Line(corner)).collect(),
    }])
}

impl Typeface for Made {
    fn number(&self) -> u64 {
        self.number
    }

    fn measures(&self) -> Measures {
        Measures {
            units: 10,
            above: 8,
            below: 2,
            next: 10,
        }
    }

    fn has(&self, sign: &str) -> bool {
        !self.lacks.contains(sign)
    }

    fn joined(&self, run: &Run<'_>) -> Vec<Joined> {
        let mut joined: Vec<Joined> = run
            .signs
            .iter()
            .enumerate()
            .map(|(sign, text)| {
                let is_near = *text == "a" && run.signs.get(sign + 1) == Some(&"v");
                let (picture, advance) = match text.chars().next().unwrap() {
                    '1' if !run.has_fixed_digits => (NARROW, 5),
                    sign => (sign.into(), 10 - i32::from(is_near) * self.nearer),
                };
                Joined {
                    picture,
                    sign,
                    advance,
                    offset: [0; 2],
                }
            })
            .collect();
        if self.has_arrows {
            let arrows = run.signs.split_inclusive(|sign| *sign != "-");
            let mut end = 0;
            for arrow in arrows {
                let begin = end;
                end += arrow.len();
                if arrow.len() > 1 && arrow.ends_with(&[">"]) {
                    joined[begin].picture = '>'.into();
                    joined[begin].advance = 20 + 10 * arrow.len() as i32;
                    joined.retain(|of| !(begin + 1..end).contains(&of.sign));
                }
            }
        }
        if run.is_from_the_right {
            joined.reverse();
        }
        joined
    }

    fn missing(&self) -> (u32, i32) {
        (MISSING, 10)
    }

    fn outline(&self, picture: u32) -> Arc<Outline> {
        Arc::new(match char::from_u32(picture) {
            Some(sign) if sign.is_whitespace() => Outline::default(),
            _ if picture == NARROW => a_box(5.0),
            _ => (self.looks)(),
        })
    }
}

/// What a program gives with this font brought along, or with the test font.
fn value(text: &str, font: Option<&Face>) -> Value {
    let program = Program {
        text,
        size: Size::Of(64, 36),
    };
    let recording = Recording::ticks(1);
    let mut value = None;
    let outcome = match font {
        Some(_) => run_each(
            &program,
            &Faces::from(font.cloned()),
            &recording,
            None,
            &mut |tick| {
                value = tick.value;
                ControlFlow::Continue(())
            },
        ),
        None => run(&program, &recording),
    };
    match outcome {
        Outcome::Values { mut ticks, .. } => {
            let value = value.or_else(|| ticks.pop()?.value);
            value.unwrap_or_else(|| panic!("no value for {text}"))
        }
        other => panic!("no values for {text}: {other:?}"),
    }
}

fn layout(text: &str, font: Option<&Face>) -> Layout {
    match value(&format!("(layout {text})"), font) {
        Value::Layout(layout) => layout,
        other => panic!("no text that is set for {text}: {other:?}"),
    }
}

/// The light of each texel.
fn drawn(text: &str, font: Option<&Face>) -> Vec<f32> {
    match value(&format!("(text {text})"), font) {
        Value::Raster {
            texels: Texels::Vector(parts),
            ..
        } => match &parts[0] {
            Texels::Float(red) => red.clone(),
            other => panic!("no colours: {other:?}"),
        },
        other => panic!("no picture for {text}: {other:?}"),
    }
}

/// What stands where: each sign with its box, and how wide and high the whole is.
fn boxes(of: &Layout) -> Vec<String> {
    let signs = of.signs.iter();
    let signs = signs.map(|sign| format!("{} {:?} {:?}", sign.text, sign.across, sign.up));
    signs.chain([format!("{:?}", of.extent)]).collect()
}

/// How many signs that are no space each line has, from above.
fn lines(of: &Layout) -> Vec<usize> {
    let lines = of.signs.chunk_by(|a, b| a.up == b.up);
    lines.map(<[Sign]>::len).collect()
}

/// The text up to behind so many signs that are no space.
fn begin(of: &str, signs: usize) -> &str {
    let seen = of.char_indices().filter(|(_, sign)| *sign != ' ');
    let last = seen.take(signs).last();
    &of[..last.map_or(0, |(at, sign)| at + sign.len_utf8())]
}

const TEXTS: [&str; 8] = [
    "\"ab 11\\nc\" :size 0.3",
    "\"ab 11\\nc\" :size 0.3 :digits :natural",
    "\"eins zwei drei-vier\" :size 0.17 :width 1.0",
    "\"eins zwei drei-vier\" :size 0.25 :width 0.6 :align :left :anchor :top",
    "\"eins zwei\\n\\ndrei\" :size 0.21 :line 1.3 :align :right :anchor :bottom",
    "\"\u{5D0}\u{5D1} 12 (ab)\" :size 0.19",
    "\"\" :size 0.2",
    "\"ab\" :size 0.0",
];

/// LETTER-09 to LETTER-29, LETTER-63: whether the pictures of a font are computed or stand as they are.
#[test]
fn a_font_with_the_measures_of_the_test_font_sets_the_same() {
    let fonts = [
        made(1),
        Made {
            lacks: "ab(",
            ..made(2)
        },
    ];
    for font in fonts.map(face) {
        for text in TEXTS {
            let (set, as_before) = (layout(text, Some(&font)), layout(text, None));
            assert_eq!(boxes(&set), boxes(&as_before), "{text}");
            let (seen, before) = (drawn(text, Some(&font)), drawn(text, None));
            assert_eq!(seen, before, "{text}");
        }
    }
}

/// LETTER-04.
#[test]
fn a_sign_without_a_picture_shows_the_one_for_that() {
    let font = face(Made {
        lacks: "x",
        ..made(1)
    });
    let pictures = layout("\"axa\" :size 0.3", Some(&font)).pictures;
    let numbers: Vec<u32> = pictures.iter().map(|of| of.number).collect();
    assert_eq!(numbers, ['a'.into(), MISSING, 'a'.into()]);
}

/// LETTER-12, LETTER-13, LETTER-24: a line is as wide as its signs join, and the next word would not fit any more.
#[test]
fn a_line_ends_by_how_its_signs_join() {
    let near = face(Made {
        nearer: 4,
        ..made(1)
    });
    let wide =
        |text: &str, font: &Face| layout(&format!("\"{text}\" :size 0.1"), Some(font)).extent[0];
    assert!(wide("avav", &near) < wide("avav", &face(made(2))));
    assert_eq!(wide("vava", &near), wide("avva", &near));
    let words = "av avav v a avavav vv avav-av av";
    let mut counts = Vec::new();
    for width in ["0.11", "0.3", "0.62", "0.85", "1.4"] {
        let text = format!("\"{words}\" :size 0.1 :width {width}");
        let lines = lines(&layout(&text, Some(&near)));
        let most: f32 = width.parse().unwrap();
        let mut rest = words;
        for &signs in &lines {
            let line = begin(rest, signs);
            assert!(wide(line, &near) <= most, "{line}");
            let more = rest[line.len()..].trim_start();
            // The first word behind it, up to where the line could have ended next.
            let is_whole = more.len() < rest.len() - line.len() || line.ends_with('-');
            let word = more.find([' ', '-']).unwrap_or(more.len());
            let word = word + usize::from(more[word..].starts_with('-'));
            let next = if is_whole { word } else { more.len().min(1) };
            let next = &rest[..rest.len() - more.len() + next];
            assert!(more.is_empty() || wide(next, &near) > most, "{next}");
            rest = more;
        }
        assert!(rest.is_empty());
        counts.push(lines.len());
    }
    assert!(counts.is_sorted_by(|a, b| a > b), "{counts:?}");
}

/// LETTER-12, LETTER-13: signs that share a picture may stand apart at the end of a line, where that alone is too wide.
#[test]
fn a_line_ends_within_an_arrow() {
    let font = face(Made {
        has_arrows: true,
        ..made(1)
    });
    let ends = |text: &str, width: &str| {
        let text = format!("\"{text}\" :size 0.1 :width {width}");
        lines(&layout(&text, Some(&font)))
    };
    // The arrow takes 0.6, and three `-` 0.3.
    assert_eq!(ends("--->", "0.62"), [1]);
    assert_eq!(ends("---> c", "0.62"), [1, 1]);
    assert_eq!(ends("ab---> c", "0.62")[0], 5);
    assert_eq!(ends("ab---> c", "0.42")[0], 4);
    assert_eq!(ends("ab---> c", "0.22")[0], 2);
    assert_eq!(ends("---> c", "0.22")[0], 2);
}

/// LETTER-13: what lies between a sign and the next one is gone where the line ends between them, however much it is.
#[test]
fn a_line_ends_behind_a_sign_that_stood_far_from_the_next() {
    let font = face(Made {
        nearer: -12,
        ..made(1)
    });
    let ends = |text: &str| {
        let text = format!("\"{text}\" :size 0.1 :width 0.25");
        lines(&layout(&text, Some(&font)))
    };
    assert_eq!(ends("bbv"), [2, 1]);
    assert_eq!(ends("bav"), [2, 1]);
    assert_eq!(ends("b av"), [1, 1, 1]);
}

/// LETTER-25.
#[test]
fn signs_from_the_right_stand_from_the_right() {
    let font = face(made(1));
    let set = layout("\"\u{5D0}\u{5D1}\u{5D2}\" :size 0.3", Some(&font));
    let numbers: Vec<u32> = set.pictures.iter().map(|of| of.number).collect();
    assert_eq!(
        numbers,
        ['\u{5D2}'.into(), '\u{5D1}'.into(), '\u{5D0}'.into()]
    );
    assert!(set.pictures.is_sorted_by(|a, b| a.at[0] < b.at[0]));
}

/// A circle around the middle of the box, by curves with so many control points.
fn a_circle(is_cubic: bool) -> Outline {
    let on = |k: usize| {
        let angle = k as f64 * std::f64::consts::TAU / 16.0;
        [5.0 + 4.0 * angle.cos(), 3.0 + 4.0 * angle.sin()]
    };
    let rounded = |of: [f64; 2]| of.map(|of| of as f32);
    let parts = (0..16).map(|k| {
        let (from, to) = (on(k), on(k + 1));
        let half = std::f64::consts::PI / 16.0;
        let far = [0, 1].map(|n| {
            let middle = [5.0, 3.0][n];
            middle + (f64::midpoint(from[n], to[n]) - middle) / half.cos().powi(2)
        });
        match is_cubic {
            // The same curve with one more degree.
            true => {
                let near = |end: [f64; 2]| [0, 1].map(|n| end[n] + 2.0 / 3.0 * (far[n] - end[n]));
                Part::Cubic([near(from), near(to), to].map(rounded))
            }
            false => Part::Quadratic([far, to].map(rounded)),
        }
    });
    Outline::new(vec![Contour {
        begin: rounded(on(0)),
        parts: parts.collect(),
    }])
}

/// LETTER-36: a curve covers what lines cover that lie much nearer to it than two probes to one another.
#[test]
fn a_curve_is_drawn_as_fine_as_one_sees_it() {
    let looks: [fn() -> Outline; 3] = [
        || a_circle(false),
        || a_circle(true),
        || {
            let corner = |k: usize| {
                let angle = k as f64 * std::f64::consts::TAU / 4096.0;
                [5.0 + 4.0 * angle.cos(), 3.0 + 4.0 * angle.sin()].map(|of| of as f32)
            };
            around(&(0..4096).map(corner).collect::<Vec<_>>())
        },
    ];
    for size in ["0.3", "1.7", "3.0"] {
        let text = format!("\"o\" :size {size}");
        let mut number = 0;
        let pictures = looks.map(|looks| {
            number += 1;
            let font = Made {
                looks,
                ..made(number)
            };
            drawn(&text, Some(&face(font)))
        });
        let [quadratic, cubic, by_lines] = pictures;
        let along = by_lines
            .iter()
            .filter(|light| (0.01..0.99).contains(*light));
        let along = along.count() as f32;
        for curves in [quadratic, cubic] {
            let differ = curves.iter().zip(&by_lines).map(|(a, b)| (a - b).abs());
            // In texels: a line lies at most a sixteenth of one beside its curve.
            assert!(differ.sum::<f32>() <= along / 16.0, "{size}");
        }
    }
}

/// Whether a program that draws a text runs, and what it draws.
fn runs(text: &str, font: &Face) -> Result<Vec<f32>, String> {
    let program = Program {
        text,
        size: Size::Of(64, 36),
    };
    let mut seen = Vec::new();
    let outcome = run_each(
        &program,
        &Faces::from(Some(font.clone())),
        &Recording::ticks(1),
        None,
        &mut |tick| {
            if let Some(Value::Raster {
                texels: Texels::Vector(parts),
                ..
            }) = tick.value
                && let Texels::Float(red) = &parts[0]
            {
                seen.clone_from(red);
            }
            ControlFlow::Continue(())
        },
    );
    match outcome {
        Outcome::Values { .. } => Ok(seen),
        other => Err(format!("{other:?}")),
    }
}

/// LETTER-34 to LETTER-36: a long text costs what one sees of it, also where some of it lies right before the camera.
#[test]
fn a_long_text_passes_the_camera() {
    let font = face(Made {
        looks: || a_circle(true),
        ..made(1)
    });
    let line = "o".repeat(400);
    let picture = |text: &str| {
        // Its line goes from far in front of the camera to far behind it, a little to the left.
        let text = format!(
            "(draw-text (layout \"{text}\" :size 0.5)
               :camera (camera :eye (vec3 0.0 0.0 0.0) :target (vec3 0.0 0.0 -1.0) :up (vec3 0.0 1.0 0.0) :fov 60.0)
               :pose (pose :pos (vec3 -0.3 0.0 0.0) :rot (turn (vec3 0.0 1.0 0.0) (* 0.5 pi))))"
        );
        runs(&text, &font).unwrap()
    };
    let seen = picture(&line);
    assert!(seen.iter().any(|&light| light > 0.0));
    assert!(seen.contains(&0.0));
    // What stands behind the camera changes nothing.
    let half = "o".repeat(200);
    let blank = "\u{A0}".repeat(200);
    let halves = [half.clone() + &blank, blank + &half];
    let halves = halves.map(|text| picture(&text));
    assert!(halves.contains(&seen));
}

/// A picture with very many corners: small teeth all around it.
fn rough() -> Outline {
    let corner = |k: usize| {
        let angle = k as f64 * std::f64::consts::TAU / 20_000.0;
        let far = 4.0 - (k % 2) as f64 * 0.05;
        [5.0 + far * angle.cos(), 3.0 + far * angle.sin()].map(|of| of as f32)
    };
    around(&(0..20_000).map(corner).collect::<Vec<_>>())
}

/// LETTER-36: a text in a font whose pictures have more corners than there is room for is drawn with fewer.
#[test]
fn a_font_with_very_many_corners_ends_no_show() {
    let fonts: [fn() -> Outline; 2] = [rough, || a_circle(true)];
    let [rough, smooth] = fonts.map(|looks| {
        let font = face(Made { looks, ..made(1) });
        let text = format!("(text \"{}\" :size 0.1)", "o".repeat(300));
        runs(&text, &font).unwrap()
    });
    assert!(smooth.iter().any(|&light| light > 0.0));
    let differ = rough.iter().zip(&smooth).map(|(a, b)| (a - b).abs());
    assert!(differ.fold(0.0, f32::max) < 0.2);
}

/// A device that is gone at the first drawing. It keeps whether the CPU would draw that fast.
#[derive(Default)]
struct Weighs(Option<bool>);

impl Device for Weighs {
    fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
        Err(Refusal::Lost(String::new()))
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.0 = Some(drawing.is_light());
        Err(Refusal::Lost(String::new()))
    }
}

/// GPU-09: a text in the signs of a font is heavy, too, where there are many large ones. A texel that many of them cover has
/// its colour only once.
#[test]
fn only_a_light_text_the_cpu_draws_for_a_device() {
    let font = face(made(1));
    for (signs, is_light) in [(1, true), (200, true), (2000, false)] {
        // Each of them covers the whole picture.
        let text = format!("(text \"{}\" :size 9.0 :line 0.0)", "a\\n".repeat(signs));
        let program = Program {
            text: &text,
            size: Size::Of(1920, 1080),
        };
        let mut device = Weighs::default();
        run_each(
            &program,
            &Faces::from(Some(font.clone())),
            &Recording::ticks(1),
            Some(&mut device),
            &mut |_| ControlFlow::Continue(()),
        );
        assert_eq!(device.0, Some(is_light), "{signs}");
    }
}
