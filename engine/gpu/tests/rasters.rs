//! Whole programs with a `generate`, its texels computed on the GPU and on the CPU (ADR-0119
//! sentence 2). What they give is not stated here (AGENTS.md rule 30), only that both give the same
//! bits. Only a GPU made of software has to: a graphics card may round otherwise (AN-03), and there
//! the tests say how many texels differ.

#[path = "shared/again.rs"]
mod again;
#[path = "../../tests/shared/clips.rs"]
mod clips;
#[path = "../../tests/shared/cues.rs"]
mod cues;
#[path = "../../tests/shared/drawings.rs"]
mod drawings;
#[path = "shared/gpus.rs"]
mod gpus;
#[path = "../../tests/shared/not_finite.rs"]
mod not_finite;
#[path = "../../tests/shared/rasters.rs"]
mod rasters;

use fugator::{Outcome, Program, Recording, Size, Texels, Value, run, run_on};
use fugator_gpu::{Compared, Gpu};
use gpus::gpus;

fn is_exact(gpu: &Gpu) -> bool {
    gpu.is_software()
}

/// What the engine says with this device and without it is the same.
fn assert_the_same(program: &Program, recording: &Recording, compared: &mut Compared) {
    let with = run_on(program, recording, compared);
    let without = run(program, recording);
    // By what is shown, so that 0.0 and -0.0 are two.
    let text = program.text;
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
    assert!(
        !compared.differs() || !is_exact(compared.gpu()),
        "{text}: {}",
        compared.counted()
    );
}

/// RASTER-09 to RASTER-11, GPU-11, GPU-16, AN-03: every texel has the same bits.
#[test]
fn every_texel_is_the_same_on_the_gpu() {
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        let of_cues = cues::PROGRAMS
            .iter()
            .map(|text| (text.to_string(), cues::TICKS));
        let of_clips = clips::programs().map(|text| (text, clips::TICKS));
        let all = rasters::all_programs().map(|text| (text, 4));
        for (text, ticks) in all.chain(of_cues).chain(of_clips) {
            let recording = Recording::of_block(&text, ticks);
            let before = compared.rasters;
            assert_the_same(&rasters::program(&text), &recording, &mut compared);
            assert!(compared.rasters > before, "{text} has a raster");
        }
        assert!(compared.not_finite > 0, "some leave the finite numbers");
        println!("{}", compared.counted());
    }
}

/// A tick that begins again on the GPU gives the same as one that does not, whatever the GPU has computed and kept in the first go.
#[test]
fn a_tick_that_begins_again_is_the_same() {
    let rasters = rasters::all_programs().map(|text| (text, 4));
    let programs = rasters.chain(drawings::programs().map(|text| (text, 3)));
    let programs: Vec<(String, usize)> = programs.collect();
    for (gpu, again) in gpus().into_iter().zip(gpus()) {
        let (mut gpu, mut again) = (gpu.that_waits(), again::Again(again.that_waits(), 0));
        let mut assert_the_same = |program: &Program, recording: &Recording| {
            let without = run_on(program, recording, &mut gpu);
            let with = run_on(program, recording, &mut again);
            assert_eq!(
                format!("{with:?}"),
                format!("{without:?}"),
                "{}",
                program.text
            );
        };
        for &(ref text, ticks) in &programs {
            assert_the_same(&rasters::program(text), &Recording::of_block(text, ticks));
        }
        for text in not_finite::programs() {
            assert_the_same(&not_finite::program(&text), &not_finite::recording(&text));
        }
        assert!(again.1 > 1000, "{} ticks", again.1);
    }
}

/// RASTER-50: a channel of a colour is rounded to binary16 on the GPU as on the CPU, whatever number it is of,
/// and one beyond that is infinite.
#[test]
fn a_channel_is_rounded_the_same_on_the_gpu() {
    let recording = Recording::ticks(rasters::TICKS_OF_ROUNDED);
    let ends = [
        "65519.99609375",
        "65520.0",
        "-65520.0",
        "300000000000000000000000000000000000000.0",
    ];
    let ends = ends
        .map(|x| format!("(generate (rel 1.0) (fn [p] (rgb p.uv.x (+ {x} (* 0.0 p.uv.x)) 0.0)))"));
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for text in ends.iter().map(String::as_str).chain([rasters::ROUNDED]) {
            assert_the_same(&rasters::program(text), &recording, &mut compared);
        }
        assert_eq!(compared.not_finite, 105, "some are infinite");
    }
}

/// NUM-22, NUM-10, STATE-43, FINITE-05 to FINITE-17: a number that is not finite may come to the texels from outside, stand
/// in the text, come out of a cell or be the first one of a cell, and it stays such a number, whatever becomes of it. Also
/// a GPU whose texels the CPU does not see gives the same, and each NaN with the bits that NUM-24 names: no other NaN may
/// look like the mark of a cell for a part that was never finite.
#[test]
fn a_number_that_is_not_finite_is_the_same_on_the_gpu() {
    let bodies = |x: &str| {
        [
            String::from(x),
            format!("(if (< {x} 1.0) 0.0 1.0)"),
            format!("(if (finite? {x}) 0.0 1.0)"),
            format!("(min {x} p.uv.x)"),
            format!("(+ {x} p.uv.x)"),
            format!("(* {x} (- p.uv.x p.uv.x))"),
            format!("(- {x} {x})"),
            format!("(if (= {x} {x}) 0.0 1.0)"),
        ]
    };
    let raster = |body: &String| format!("(generate (rel 1.0) (fn [p] {body}))");
    let written = format!("4{}.0", "0".repeat(38));
    let mut texts: Vec<String> = bodies(&written).iter().map(raster).collect();
    for x in ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)"] {
        let from_outside = bodies("x");
        texts.extend((from_outside.iter()).map(|body| format!("(let [x {x}] {})", raster(body))));
    }
    texts.extend(not_finite::programs());
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for text in &texts {
            let (recording, before) = (not_finite::recording(text), compared.rasters);
            assert_the_same(&not_finite::program(text), &recording, &mut compared);
            assert!(compared.rasters > before, "{text} has a raster");
        }
        assert!(compared.not_finite > 1000, "{}", compared.counted());
        println!("{}", compared.counted());
    }
    for mut gpu in gpus().into_iter().filter(is_exact) {
        let mut all_nan = 0;
        for text in &texts {
            let (program, recording) = (not_finite::program(text), not_finite::recording(text));
            let with = run_on(&program, &recording, &mut gpu);
            let without = run(&program, &recording);
            assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            let Outcome::Values { ticks, .. } = with else {
                panic!("{text}: {with:?}");
            };
            let nan = ticks
                .iter()
                .filter_map(|tick| tick.value.as_ref())
                .flat_map(nan_in);
            for bits in nan {
                assert_eq!(bits, f32::NAN.to_bits(), "{text}");
                all_nan += 1;
            }
        }
        assert!(all_nan > 0, "some texels are NaN");
    }
}

/// RASTER-50, GPU-09, FINITE-08: a colour whose texels stay on the GPU is the same as on the CPU, whoever reads it there: a kernel
/// that reads all of its channels, one or two of them, or one as a raster of its own; a cell, which takes none that is not
/// finite; and a kernel that chooses one of several, some of which come from the CPU.
#[test]
fn a_colour_is_the_same_wherever_it_lies() {
    let whole = "(texel c p.px)";
    let bodies = [
        format!("(let [q {whole}] (rgba q.a q.b q.g q.r))"),
        format!("(* 0.5 (+ {whole} (sample c (vec2 p.uv.y p.uv.x) :edge :wrap)))"),
        format!("(let [q {whole}] q.g)"),
        format!("(let [q {whole}] (- q.b q.a))"),
        "(+ (texel c.g p.px) (texel c.a (ivec2 p.px.y p.px.x) :edge :zero))".to_string(),
        "(+ (texel c.r p.px) (texel c.r (ivec2 0 0)))".to_string(),
        "(rgb (texel c.b p.px) (texel d.b p.px) (texel d.g p.px))".to_string(),
        "(let [q (texel r p.px)] (L :of (* 0.5 q.of) :at (+ q.at q.of.b) :n q.n))".to_string(),
        "(let [q (texel (or-else (at all (mod p.px.x 4)) c) p.px)] (+ q (texel e p.px)))"
            .to_string(),
        "(let [q (texel (or-else (at some (mod p.px.x 4)) c.a) p.px)] (* 2.0 q))".to_string(),
        "(texel s p.px)".to_string(),
        "(let [q (texel s p.px)] (+ q.r q.a))".to_string(),
    ];
    // One of the four is not finite for some texels, another one in each program.
    let channels = [
        "(/ 1.0 (- (float p.px.x) h))",
        "(* h p.uv.x -0.3)",
        "(- p.uv.y (* 0.1 h))",
        "(* 0.00001 p.uv.x)",
    ];
    let rasters = "d (+ (prev d c) (* 0.25 c))
        e (fill (rel 1.0) (rgba 0.1 0.2 h 0.7))
        s (+ (* 0.5 (prev s e)) c)
        r (generate (rel 1.0) (fn [p] (L :of (texel d p.px) :at p.uv :n p.px.x)))
        all [c d e] some [c.r c.g d.b]";
    let program = |(turn, body): (usize, &String)| {
        let [r, g, b, a] = [0, 1, 2, 3].map(|k| channels[(k + turn) % 4]);
        format!(
            "(defrecord L (of Color) (at Vec2) (n Int))
             (let [t (+ (prev t 0) 1) h (float t) c (generate (rel 1.0) (fn [p] (rgba {r} {g} {b} {a}))) {rasters}]
               (generate (rel 1.0) (fn [p] {body})))"
        )
    };
    let programs: Vec<String> = bodies.iter().enumerate().map(program).collect();
    let cells = bodies.iter().rev().take(2);
    let cells = cells.flat_map(|body| (0..4).map(move |turn| (turn, body)));
    let programs = [programs, cells.map(program).collect()].concat();
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for text in &programs {
            let (program, recording) = (rasters::program(text), Recording::ticks(6));
            assert_the_same(&program, &recording, &mut compared);
        }
        assert!(compared.not_finite > 0, "{}", compared.counted());
    }
    for mut gpu in gpus().into_iter().filter(is_exact) {
        for text in &programs {
            let (program, recording) = (rasters::program(text), Recording::ticks(6));
            let with = run_on(&program, &recording, &mut gpu);
            let without = run(&program, &recording);
            assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
            assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
        }
    }
}

/// The bits of each NaN among the texels of this value.
fn nan_in(value: &Value) -> Vec<u32> {
    fn of_texels(texels: &Texels) -> Vec<u32> {
        match texels {
            Texels::Float(all) => {
                let nan = all.iter().filter(|x| x.is_nan());
                nan.map(|x| x.to_bits()).collect()
            }
            Texels::Vector(parts) => parts.iter().flat_map(of_texels).collect(),
            _ => Vec::new(),
        }
    }
    match value {
        Value::Raster { texels, .. } => of_texels(texels),
        _ => Vec::new(),
    }
}

/// NUM-02, NUM-10: a zero in a branch keeps its sign, whatever stands in the other one. A compiler of a
/// shader that sees both numbers can lose it.
#[test]
fn a_zero_in_a_branch_keeps_its_sign() {
    let numbers = [
        "0.0",
        "-0.0",
        "1.0",
        "-1.0",
        "(float 0)",
        "(float 1)",
        "(float -1)",
        "(- p.uv.x p.uv.x)",
        "(* p.uv.x -0.0)",
    ];
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for one in numbers {
            for other in numbers {
                let text = format!("(generate (rel 1.0) (fn [p] (if (< p.px.x 1) {one} {other})))");
                let program = rasters::program(&text);
                let recording = Recording::ticks(1);
                run_on(&program, &recording, &mut compared);
                assert!(
                    !compared.differs() || !is_exact(compared.gpu()),
                    "{text}: {}",
                    compared.counted()
                );
            }
        }
        assert_eq!(compared.rasters, numbers.len() * numbers.len());
    }
}

/// LIB-21, LIB-22: a number whose sign is turned or taken away is rounded to a whole one as on
/// the CPU. The compiler of Windows gave up at `(round (- 1.0))` while a shader said it with `-`.
#[test]
fn a_number_without_its_sign_is_rounded() {
    let numbers = [
        "1.0",
        "0.7",
        "3.0",
        "-0.3",
        "-0.0",
        "p.uv.x",
        "(* p.uv.x -7.0)",
    ];
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for whole in ["floor", "ceil", "round"] {
            for sign in ["-", "abs"] {
                for number in numbers {
                    let text = format!("(generate (rel 1.0) (fn [p] ({whole} ({sign} {number}))))");
                    let program = rasters::program(&text);
                    let recording = Recording::ticks(1);
                    run_on(&program, &recording, &mut compared);
                    assert!(
                        !compared.differs() || !is_exact(compared.gpu()),
                        "{text}: {}",
                        compared.counted()
                    );
                }
            }
        }
        assert_eq!(compared.rasters, 3 * 2 * numbers.len());
    }
}

/// RASTER-10, RASTER-11: the place of a texel is the same in every row, layer and size, also where
/// the texels take more than one row of workgroups.
#[test]
fn every_place_is_the_same_on_the_gpu() {
    let recording = Recording::ticks(1);
    let sizes = [
        "(rel 1.0)",
        "(vox 255 1 1)",
        "(vox 1 257 1)",
        "(vox 3 5 7)",
        "(vox 4099 13 2)",
        "(vox 8388607 1 1)",
        // As many texels as the engine counts.
        "(vox 8192 4096 1)",
    ];
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for size in sizes {
            let volume = size != "(rel 1.0)";
            let field = if volume { "uvw" } else { "uv" };
            let bodies = [
                format!("(if (< p.px.y 3) p.{field}.x p.{field}.y)"),
                if volume { "p.uvw.z" } else { "p.px.x" }.to_string(),
            ];
            for body in bodies {
                let text = format!("(generate {size} (fn [p] {body}))");
                let program = Program {
                    text: &text,
                    size: Size::Of(1921, 1081),
                };
                let on_the_gpu = run_on(&program, &recording, &mut compared);
                assert!(
                    matches!(on_the_gpu, Outcome::Values { .. }),
                    "{text} has a value"
                );
                assert!(
                    !compared.differs() || !is_exact(compared.gpu()),
                    "{text}: {}",
                    compared.counted()
                );
            }
        }
        println!("{}", compared.counted());
    }
}

/// A raster of the CPU that a kernel gets more than once goes to the GPU once: five of this size would not fit
/// into the largest buffer that every device has to take (`README.md`).
#[test]
fn a_raster_goes_up_once() {
    for mut gpu in gpus() {
        let text = "(let [a (fill (pixels 3840 2160) 0.5) s (+ a a a a a)] (texel s (ivec2 9 9)))";
        let recording = Recording::ticks(1);
        let outcome = run_on(&Program::new(text), &recording, &mut gpu);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        let texels = 3840 * 2160;
        assert_eq!(gpu.travelled().up / (4 * texels), 1);
    }
}

/// GPU-09: loops lie in one another as deep as a compiler of shaders goes; deeper ones stop before it
/// gets them.
#[test]
fn a_shader_goes_as_deep_as_the_engine_counts() {
    let recording = Recording::ticks(1);
    let loops = |deep: usize| {
        let begin = "(fold p.px.x (range 0) (fn [s i] (+ s ".repeat(deep);
        format!(
            "(generate (vox 2 1 1) (fn [p] {begin}1{}))",
            ")))".repeat(deep)
        )
    };
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for (deep, stops) in [(1, false), (32, false), (33, true), (126, true)] {
            let text = loops(deep);
            let program = Program::new(&text);
            match run_on(&program, &recording, &mut compared) {
                Outcome::Stop { reason, .. } => {
                    assert_eq!(reason, "larger kernels than the engine counts");
                    assert!(stops, "{text}");
                }
                with => {
                    assert_eq!(
                        format!("{with:?}"),
                        format!("{:?}", run(&program, &recording))
                    );
                    assert!(!stops, "{text}");
                }
            }
        }
        assert!(!compared.differs(), "{}", compared.counted());
    }
}

/// DRAW-50, LETTER-43, GPU-09: the CPU draws into what the GPU has computed, and the GPU reads the picture. Where a card
/// rounds otherwise, the test says how many texels differ.
#[test]
fn a_drawing_goes_from_the_gpu_and_back() {
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        for text in drawings::programs() {
            let program = Program {
                text: &text,
                size: Size::Of(64, 36),
            };
            let recording = Recording::ticks(3);
            let before = compared.rasters;
            let with = run_on(&program, &recording, &mut compared);
            let without = run(&program, &recording);
            assert!(
                matches!(without, Outcome::Values { .. }),
                "{text}: {without:?}"
            );
            assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            assert!(compared.rasters > before, "{text} has a raster");
        }
        assert!(
            !compared.differs() || !is_exact(compared.gpu()),
            "{}",
            compared.counted()
        );
        println!("{}", compared.counted());
    }
}

/// GPU-09: a raster that the GPU cannot compute stops the program, and the CPU, which could, does
/// not compute it instead.
#[test]
fn what_the_gpu_cannot_compute_stops() {
    let recording = Recording::ticks(1);
    for mut gpu in gpus() {
        for (size, body) in [
            (
                "(vox 2 1 1)",
                "(count (iterate (range 2) 2 (fn [x i] (range 3))))",
            ),
            ("(vox 8388609 1 1)", "1"),
        ] {
            let text = format!("(generate {size} (fn [p] {body}))");
            let program = Program::new(&text);
            let without = run(&program, &recording);
            assert!(matches!(without, Outcome::Values { .. }), "{text}");
            let with = run_on(&program, &recording, &mut gpu);
            assert!(matches!(with, Outcome::Stop { .. }), "{text}");
        }
    }
}
