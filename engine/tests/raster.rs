//! Relations between the answers to programs with `rel`, `vox`, `size-of` and `generate`
//! (AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the
//! model judges that.

use fugator::{Outcome, Program, Recording, Size, Value, run};

const TICKS: usize = 4;

fn answer(text: &str, size: Size) -> Outcome {
    run(&Program { text, size }, &Recording::ticks(TICKS))
}

/// The sides that the program gives in each tick, which are the same in all of them here.
fn sides(text: &str, size: Size) -> Vec<u32> {
    let outcome = answer(text, size);
    let Outcome::Values { ticks, .. } = &outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    let mut all = ticks.iter().map(|tick| match &tick.value {
        Some(Value::Size(sides)) => sides.clone(),
        other => panic!("no size for {text}: {other:?}"),
    });
    let first = all.next().expect("a tick");
    assert!(all.all(|sides| sides == first), "{text}");
    first
}

/// The findings as code and line, where the program has an error.
fn errors(text: &str, size: Size) -> Vec<(String, u32)> {
    match answer(text, size) {
        Outcome::Error { findings } => findings.into_iter().map(|f| (f.code, f.line)).collect(),
        other => panic!("no error in {text}: {other:?}"),
    }
}

const FACTORS: &[&str] = &["-2.0", "0.0", "0.0001", "0.1", "0.5", "0.75", "1.0", "1.5"];

const LENGTHS: &[u32] = &[1, 2, 3, 10, 30, 1081, 1920, 1921, 4096];

/// RASTER-18: each direction is computed for itself, and no side is under 1.
#[test]
fn each_side_of_a_size_of_reference_counts_for_itself() {
    for factor in FACTORS {
        let text = format!("(rel {factor})");
        for &width in LENGTHS {
            for &height in LENGTHS {
                let both = sides(&text, Size::Of(width, height));
                let square = |side| sides(&text, Size::Of(side, side))[0];
                assert_eq!(both, [square(width), square(height)], "{text}");
                assert!(both.iter().all(|&side| side >= 1), "{text}");
            }
        }
    }
}

/// RASTER-18: a greater factor and a greater size of reference give no smaller side.
#[test]
fn a_greater_factor_gives_no_smaller_side() {
    for &length in LENGTHS {
        let mut before = 0;
        for factor in FACTORS {
            let side = sides(&format!("(rel {factor})"), Size::Of(length, 1))[0];
            assert!(side >= before, "{factor} of {length}");
            before = side;
        }
    }
}

/// RASTER-20: a side of `vox` under 1 counts as 1, also one that is computed.
#[test]
fn a_side_under_one_counts_as_one() {
    let small = ["0", "-1", "-7", "(- 1 4)", "(let [n (- (prev n 0) 1)] n)"];
    for side in small {
        for place in 0..3 {
            let with = |side: &str| {
                let mut of = ["2", "3", "4"];
                of[place] = side;
                format!("(vox {})", of.join(" "))
            };
            assert_eq!(
                sides(&with(side), Size::Without),
                sides(&with("1"), Size::Without),
                "{side} at {place}"
            );
        }
    }
}

/// RASTER-15, RASTER-17: the size of reference concerns only a program with `rel`; without one,
/// that program is an error, also where nobody needs the size.
#[test]
fn only_rel_needs_a_size_of_reference() {
    for text in ["(vox 2 3 4)", "(let [s (vox 1 2 3)] s)", "(+ 1 2)"] {
        let without = answer(text, Size::Without);
        assert_eq!(answer(text, Size::Of(4, 2)), without, "{text}");
        assert_eq!(answer(text, Size::Unknown), without, "{text}");
    }
    for text in ["(rel 0.5)", "(let [s (rel 0.5)] 3)"] {
        assert_eq!(
            errors(text, Size::Without),
            errors(text, Size::Unknown),
            "{text}"
        );
        let with = answer(text, Size::Of(4, 2));
        assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
    }
}

/// RASTER-14, PURE-56: what is wrong in a `fn` is wrong in it as the delegate of a `generate`, at
/// the same line, and the state in it is wrong once more.
#[test]
fn a_delegate_has_the_findings_of_a_fn() {
    let bodies = [
        "(let [n (+ (prev n 0.0) 1.0)] n)",
        "(let [n (+ (prev n 0.0)\n 1.0)]\n n)",
        "(+ 1.0\n (prev 2.0 1.0))",
        "(every-when true 1.0)",
        "\n (let [a (+ b 1) b (+ a 1)] 1)",
    ];
    for body in bodies {
        let of_fn = errors(&format!("(let [f\n (fn [p] {body})] 1)"), Size::Without);
        let of_delegate = errors(
            &format!("(generate (vox 1 1 1)\n (fn [p] {body}))"),
            Size::Without,
        );
        for found in &of_fn {
            assert!(of_delegate.contains(found), "{found:?} in {body}");
        }
        let lines = |of: &[(String, u32)]| {
            let mut lines: Vec<u32> = of.iter().map(|(_, line)| *line).collect();
            lines.dedup();
            lines
        };
        assert_eq!(lines(&of_delegate), lines(&of_fn), "{body}");
        let state = body.contains("prev") || body.contains("every-when");
        assert_eq!(of_delegate.len() > of_fn.len(), state, "{body}");
    }
}

/// Operators that the GPU does not run, each in one line, called with a `Float`.
const NOT_ON_THE_GPU: &[&str] = &[
    "(defop f [(x Float)] -> Float (if (= \"a\" \"b\") x 1.0))",
    "(defop f [(x Float)] -> Float (if (< x 0.0) x (f (- x 1.0))))",
    "(defop g [(x Float)] -> Float (if (= \"a\" \"b\") x 1.0)) (defop f [(x Float)] -> Float (g x))",
    "(defop g [(x Float)] -> Float (if (< x 0.0) x (g (- x 1.0)))) (defop f [(x Float)] -> Float (g x))",
];

/// GPU-23, GPU-25: what the GPU does not run is found at the call in the GPU body, however far
/// away it stands, and not where it is written.
#[test]
fn a_finding_on_the_gpu_stands_at_the_call_there() {
    for defop in NOT_ON_THE_GPU {
        let at = |lines: usize, call: &str| {
            let away = "\n".repeat(lines);
            let text = format!("{defop}\n{away}(generate (vox 1 1 1) (fn [p] {call}))");
            errors(&text, Size::Without)
        };
        let near = at(0, "(f p.uvw.x)");
        assert!(!near.is_empty(), "{defop}");
        for lines in [1, 5] {
            let away: Vec<(String, u32)> = near
                .iter()
                .map(|(code, line)| (code.clone(), line + lines as u32))
                .collect();
            assert_eq!(at(lines, "(f p.uvw.x)"), away, "{defop}");
        }
        // Two calls in one line are one finding, in two lines two.
        assert_eq!(at(0, "(+ (f p.uvw.x) (f 1.0))"), near, "{defop}");
        assert_eq!(
            at(0, "(+ (f p.uvw.x)\n (f 1.0))").len(),
            2 * near.len(),
            "{defop}"
        );
    }
}

/// The same operators outside a GPU body have no finding of the GPU.
#[test]
fn on_the_cpu_the_same_operator_is_no_error() {
    for defop in NOT_ON_THE_GPU {
        let text = format!("{defop} (f -1.0)");
        let outcome = answer(&text, Size::Without);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
    }
}

/// No program with these forms makes the engine abort, and each gives the same twice; an error of
/// a program is one whatever its size of reference, and a name in between changes no answer.
#[test]
fn every_program_of_rasters_has_one_answer() {
    let sizes = [
        "(rel 1.0)",
        "(vox 2 1 2)",
        "(rel 1)",
        "(if true (rel 1.0) (rel 0.5))",
        "(if true (rel 1.0) (vox 1 1 1))",
        "(size-of (generate (rel 0.5) (fn [q] 1)))",
        "3",
    ];
    let delegates = [
        "(fn [p] 1.0)",
        "(fn [p] p)",
        "(fn [p] p.uv.x)",
        "(fn [p] p.uvw.z)",
        "(fn [p] (+ p.px.x 1))",
        "(fn [p] (+ p.uv.x 1))",
        "(fn [p] p.nothing)",
        "(fn [p] (p 1))",
        "(fn [p] (if p 1 2))",
        "(fn [p] (generate (rel 1.0) (fn [q] p.uv.x)))",
        "(fn [p] (if (< p.px.x 1) \"a\" \"b\"))",
        "(fn [p] (prev p 1))",
        "(fn [] 1)",
        "(fn [p q] 1)",
        "7",
    ];
    let around = [
        "RASTER",
        "(size-of RASTER)",
        "(+ RASTER 1.0)",
        "(if RASTER 1 2)",
        "(not (= RASTER RASTER))",
        "(prev RASTER RASTER)",
        "(if true RASTER RASTER)",
        "(reset-when RASTER 1)",
        "((fn [r] r) RASTER)",
        "(defop f [(x Float)] -> Float x) (f RASTER)",
        "(generate RASTER (fn [p] 1))",
        "(generate (rel 1.0) RASTER)",
        "(do RASTER 3)",
    ];
    for size in sizes {
        for delegate in delegates {
            for place in around {
                let written = format!("(generate {size} {delegate})");
                let text = place.replace("RASTER", &written);
                let with = answer(&text, Size::Of(3, 2));
                assert_eq!(answer(&text, Size::Of(3, 2)), with, "{text}");
                if let Outcome::Error { findings } = &with
                    && let Outcome::Error { findings: without } = answer(&text, Size::Without)
                {
                    let found = findings.iter().all(|f| without.contains(f));
                    assert!(found, "{text}: {findings:?}, {without:?}");
                }
                let named = place.replace("RASTER", &format!("(let [s {size}] {written})"));
                let named = named.replace(&format!("generate {size}"), "generate s");
                if let (Outcome::Values { .. } | Outcome::Error { .. }, other) =
                    (&with, answer(&named, Size::Of(3, 2)))
                    && !matches!(other, Outcome::Stop { .. })
                {
                    assert_eq!(other, with, "{named}");
                }
            }
        }
    }
}
