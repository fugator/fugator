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

/// The bits of a value that a texel can have.
fn bits(value: &Value) -> String {
    match value {
        Value::Float(x) => format!("Float {:08x}", x.to_bits()),
        other => format!("{other:?}"),
    }
}

/// The value of each tick.
fn values(text: &str, size: Size) -> Vec<Value> {
    let outcome = answer(text, size);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    ticks.into_iter().filter_map(|tick| tick.value).collect()
}

/// The size of the raster of each tick, and the bits of its texels.
fn rasters(text: &str, size: Size) -> Vec<(Vec<u32>, Vec<String>)> {
    let ticks = values(text, size).into_iter().map(|value| match value {
        Value::Raster { size, texels: of } => {
            (size, of.values().map(|value| bits(&value)).collect())
        }
        other => panic!("no raster for {text}: {other:?}"),
    });
    ticks.collect()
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

/// RASTER-16, RASTER-17, DRAW-22: an output gives `main` the size of its device, and where nobody says that one,
/// a run stops at the `(rel k)` that needs it, or at the target.
#[test]
fn an_output_that_nobody_measures_stops_at_what_needs_its_size() {
    let lamp = "(DmxOut d :universe 1 :in [(x Float :at 1)])\n";
    let corners = "(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)";
    let bodies = [
        (
            "rel",
            "(output main\n (generate (rel 1.0) (fn [p] 1.0)))".to_string(),
        ),
        ("rel", format!("{lamp}(do (output d.x 1.0) (rel 1.0))")),
        (
            "rel",
            format!("(defisland i :tick 40 (output d.x 1.0))\n(rel 1.0)\n{lamp}"),
        ),
        (
            "draw",
            format!(
                "(output main\n (draw (mesh [{corners}]) :fragment (fn [f i] (rgb 1.0 1.0 1.0))))"
            ),
        ),
    ];
    for (word, text) in &bodies {
        let without = answer(text, Size::Unknown);
        let Outcome::Stop {
            findings,
            at: Some(at),
            ..
        } = &without
        else {
            panic!("{text}: {without:?}");
        };
        assert!(findings.is_empty(), "{text}");
        assert_eq!((at.word.as_deref(), at.line), (Some(*word), 2), "{text}");
        assert!(!errors(text, Size::Without).is_empty(), "{text}");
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
        // A call that gets a raster is lifted, and the body computes on the GPU too.
        let lifted = format!("{defop}\n(f (generate (vox 1 1 1) (fn [p] 1.0)))");
        assert_eq!(errors(&lifted, Size::Without), near, "{lifted}");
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

/// GPU-30, RASTER-28, RASTER-41: a raster as a condition or as a side of a size is the same error
/// behind a name, in the branches of an `if` and in a `let`. Where the text shows it less plainly the
/// engine may stop, and it says nothing else.
#[test]
fn a_raster_is_as_wrong_behind_a_name() {
    let places = [
        "(rel RASTER)",
        "(vox 1 RASTER 1)",
        "(generate (rel RASTER) (fn [p] 1))",
        "(if RASTER 1 2)",
        "(reset-when RASTER 1)",
        "(every-when RASTER 1)",
    ];
    let written = "(generate (rel 1.0) (fn [p] true))";
    let plain = [
        "(let [r RASTER] r)",
        "(let [s 1] RASTER)",
        "(if true RASTER RASTER)",
        "(let [f (fn [p] true)] (generate (rel 1.0) f))",
        "(let [s (rel 1.0) t s] (generate t (fn [p] true)))",
    ];
    let less = [
        "(do RASTER)",
        "(|> (rel 1.0) (generate (fn [p] true)))",
        "(let [s (let [t (rel 1.0)] t)] (generate s (fn [p] true)))",
        "(if true RASTER (generate (rel 2.0) (fn [p] true)))",
    ];
    for place in places {
        let error = errors(&place.replace("RASTER", written), Size::Of(2, 1));
        for way in plain.iter().chain(&less) {
            let text = place.replace("RASTER", &way.replace("RASTER", written));
            match answer(&text, Size::Of(2, 1)) {
                Outcome::Stop { .. } if less.contains(way) => {}
                _ => assert_eq!(errors(&text, Size::Of(2, 1)), error, "{text}"),
            }
        }
    }
    // On a circle nothing says that the name is a raster (TYPE-30): it has the finding of any other circle.
    let circle = errors("(let [r (+ r 1)] r)", Size::Of(2, 1));
    for on_a_circle in [
        "(generate (rel 1.0) (fn [p] (if r 1 2)))",
        "(generate (rel r) (fn [p] true))",
    ] {
        let found = errors(&format!("(let [r {on_a_circle}] r)"), Size::Of(2, 1));
        assert_eq!(found, circle, "{on_a_circle}");
    }
}

/// NUM-08, TYPE-02: a literal without a point beside a `Float` from outside is the same number with
/// one. Where a form of rasters stands between them the engine may stop (#361), and it gives nothing
/// else.
#[test]
fn a_literal_beside_a_name_is_no_other_number() {
    let programs = [
        "(let [h 0.5] (generate (rel 1.0) (fn [p] (* h ONE))))",
        "(let [h 0.5] (generate (rel 1.0) (fn [p] (+ (* h ONE) 0.5))))",
        "(let [h 0.5] (generate (rel 1.0) (fn [p] (if false h ONE))))",
        "(let [h 0.5 f (fn [p] (* h ONE))] (generate (rel 1.0) f))",
        "(let [h 0.5] (rel (* h ONE)))",
        "(let [h ONE s (rel h)] (prev h 0.5))",
        "(let [h ONE r (generate (rel 1.0) (fn [p] h))] (+ h 0.5))",
        "(let [h 0.5 k ONE] (generate (rel 1.0) (fn [p] (prev k h))))",
        "(let [w (fn [x] (generate (rel x) (fn [p] (+ x ONE))))] (w 0.5))",
        "(let [f (fn [x] (* x ONE))] (generate (rel (f 0.5)) (fn [p] (f 2.0))))",
    ];
    for program in programs {
        let pointed = answer(&program.replace("ONE", "1.0"), Size::Of(4, 2));
        let other = answer(&program.replace("ONE", "1"), Size::Of(4, 2));
        if !matches!(other, Outcome::Stop { .. }) {
            assert_eq!(other, pointed, "{program}");
        }
    }
}

/// A `for-each` gives for each element the raster that its body gives with the element written into
/// it, and its findings do not hang on how many elements there are (GPU-68).
#[test]
fn an_element_gives_the_raster_of_its_body() {
    let bodies = [
        "(generate (rel 1.0) (fn [p] (+ p.px.x n)))",
        "(generate (vox n 2 1) (fn [p] (if (= p.px.y 1) n p.px.x)))",
        "(let [f (fn [k] (* k n))] (generate (vox 2 n 1) (fn [p] (f p.px.y))))",
    ];
    let findings = |text: &str| match answer(text, Size::Of(3, 2)) {
        Outcome::Values { findings, .. } => findings,
        other => panic!("no values for {text}: {other:?}"),
    };
    for body in bodies {
        let text = |elements: &str| format!("(for-each [n [{elements}]]\n {body})");
        assert_eq!(findings(&text("1 3 2")), findings(&text("2")), "{body}");
        let alone = |n: &str| {
            let of = values(&format!("(let [n {n}] {body})"), Size::Of(3, 2));
            of[0].clone()
        };
        let each = Value::List(["1", "3", "2"].map(alone).to_vec());
        for value in values(&text("1 3 2"), Size::Of(3, 2)) {
            assert_eq!(value, each, "{body}");
        }
    }
}

/// Rasters for the elements of a list are too many for any memory: the engine stops before.
#[test]
fn too_many_texels_in_a_tick_stop_the_program() {
    let one = |side: u32| {
        let of = format!("(generate (vox {side} {side} 1) (fn [q] n))");
        format!("(count (for-each [n (range 1024)] {of}))")
    };
    let few = answer(&one(2), Size::Without);
    assert!(matches!(few, Outcome::Values { .. }), "{few:?}");
    let many = answer(&one(4096), Size::Without);
    assert!(matches!(many, Outcome::Stop { .. }), "{many:?}");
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
        "(select RASTER RASTER 1)",
        "(+ (- RASTER) RASTER)",
        "(defop f [(x Float) (y Int)] -> Bool (< x 0.5)) (not (f RASTER 3))",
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

/// Bodies of a delegate, with names that both branches of an `if` read, closures and calls.
const BODIES: &[&str] = &[
    "p.px.x",
    "(+ (* 10 p.px.y) (- p.size.x p.px.x))",
    "(* (+ p.uv.x 0.1) (- p.uv.y 0.7))",
    "(< p.uv.x p.uv.y)",
    "(let [a (* p.px.x p.px.x) b (+ a p.px.y)] (if (< a b) (if (= a 4) b a) (- b a)))",
    "(let [a (/ 1.0 (+ p.uv.x p.uv.y))] (if (< p.uv.x 0.5) (if (< p.uv.y 0.5) a 1.0) (* a a)))",
    "(let [f (fn [x] (+ x p.px.y)) g (fn [x] (f (* x p.px.x)))] (if (= p.px.x 1) (f 2) (g 3)))",
    "(let [add (fn [k] (fn [x] (+ x k))) f (add p.px.x) g (add p.px.y)] (- (f 1) (g 5)))",
    "(let [a 7] (if (= p.px.x 100) (mod 7 0) a))",
    "(twice (if (= (mod p.px.x 2) 0) p.uv.x 3.0))",
    "(let [f (fn [x] (twice (twice x)))] (if (< p.uv.x 0.3) (f p.uv.y) (twice (f p.uv.x))))",
    "(match (if (< p.uv.x 0.5) (A p.uv.y) (B)) ((A x) (* x 2.0)) ((B) 0.25))",
    "(let [q (P :a p.uv.x :b p.px.y) r (with q :b (+ q.b 1))] (if (= r.b 1) r.a 0.5))",
];

const DEFOPS: &str = "(defop twice [(x Float)] -> Float (if (< x 1.0) (+ x x) (* x 2.0))) \
                      (defenum E (A Float) (B)) (defrecord P (a Float) (b Int)) ";

/// RASTER-09 to RASTER-11: each texel is what the body gives on the top level with the numbers of
/// its place written into it.
#[test]
fn a_texel_is_the_body_with_its_place_written_in() {
    for body in BODIES {
        for (width, height) in [(1, 1), (3, 2), (5, 4)] {
            let text = format!("{DEFOPS}(generate (rel 1.0) (fn [p] {body}))");
            let mut each = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    let middle = |of: u32, all: u32| (of as f32 + 0.5) / all as f32;
                    let written = body
                        .replace("p.px.x", &x.to_string())
                        .replace("p.px.y", &y.to_string())
                        .replace("p.size.x", &width.to_string())
                        .replace("p.uv.x", &format!("{:?}", middle(x, width)))
                        .replace("p.uv.y", &format!("{:?}", middle(y, height)));
                    let of = values(&format!("{DEFOPS}{written}"), Size::Without);
                    each.push(bits(&of[0]));
                }
            }
            let raster = &rasters(&text, Size::Of(width, height))[0];
            assert_eq!(raster, &(vec![width, height], each), "{body}");
        }
    }
}

/// RASTER-10: what reads only the place of a texel, and not the size, gives the same in a raster of
/// another size, also in a large one.
#[test]
fn a_larger_raster_has_the_same_texels_at_the_same_places() {
    let body = "(let [a (* p.px.x 1000)] (if (< p.px.x p.px.y) (+ a p.px.y) (- p.px.y a)))";
    let text = format!("(generate (rel 1.0) (fn [p] {body}))");
    let (_, large) = rasters(&text, Size::Of(130, 70)).swap_remove(0);
    for (width, height) in [(1, 1), (7, 5), (41, 26), (64, 32), (130, 9)] {
        let (_, small) = rasters(&text, Size::Of(width, height)).swap_remove(0);
        for (y, row) in small.chunks(width as usize).enumerate() {
            assert_eq!(row, &large[130 * y..][..width as usize], "row {y}");
        }
    }
}

/// RASTER-04: in a volume the layers lie behind one another, each like a texture of its two sides.
#[test]
fn a_layer_of_a_volume_is_a_texture() {
    for body in ["(+ p.px.x (* p.px.y 10))", "(< p.px.y p.px.x)"] {
        let of = format!("(fn [p] {body})");
        let flat = rasters(&format!("(generate (rel 1.0) {of})"), Size::Of(4, 3));
        let deep = rasters(&format!("(generate (vox 4 3 5) {of})"), Size::Without);
        assert_eq!(deep[0].1.len(), 5 * flat[0].1.len());
        for layer in deep[0].1.chunks(12) {
            assert_eq!(layer, flat[0].1, "{body}");
        }
    }
}

/// GPU-79: a delegate that has a name of its own first gives the same as one that stands in the call, also where the
/// type of its place is known only at the call. The model does not see that where a function in it gives a function, nor
/// an error that hangs on the type (#593), and there the engine stops.
#[test]
fn a_delegate_from_a_let_gives_the_same_as_one_in_the_call() {
    for body in BODIES.iter().chain(&[
        "(- p.uv.x p.uv.y)",
        "(let [a p.uv] (+ a.x a.y))",
        "(if (< p.uv.x p.uv.y) p.uv.x 0.0)",
    ]) {
        let delegate = format!("(fn [p] {body})");
        for given in [
            format!("(generate (rel 1.0) {delegate})"),
            format!("(sum (generate (rel 1.0) {delegate}))"),
            format!("(sample (generate (rel 1.0) {delegate}) (vec2 0.3 0.7))"),
        ] {
            let of = |text: &str| answer(&format!("{DEFOPS}{text}"), Size::Of(3, 2));
            let named = given.replace(&delegate, &format!("(let [z {delegate}] z)"));
            let around = format!("(let [z {delegate}] {})", given.replace(&delegate, "z"));
            let there = of(&given);
            let is_unseen =
                body.contains("(fn [k] (fn [x]") || matches!(there, Outcome::Error { .. });
            for text in [named, around] {
                match of(&text) {
                    Outcome::Stop { reason, .. } if is_unseen => {
                        assert_eq!(reason, "fault of the model", "{text}");
                    }
                    outcome => assert_eq!(format!("{outcome:?}"), format!("{there:?}"), "{text}"),
                }
            }
        }
    }
}

/// GPU-13, INCR-01: what stands outside the delegate has one value in the tick, in every texel the
/// one it has there.
#[test]
fn a_name_from_outside_is_the_same_in_every_texel() {
    for outside in [
        "(let [n (+ (prev n 0) 1)] n)",
        "(let [g (not (prev g false))] (if g 1.5 2.5))",
        "(let [g (not (prev g false))] (every-when g (let [n (+ (prev n 0) 1)] n)))",
        "(entered?)",
        "(twice 0.3)",
    ] {
        let alone = values(&format!("{DEFOPS}{outside}"), Size::Without);
        for delegate in [
            "(fn [p] o)",
            "(fn [p] (let [f (fn [] o)] (f)))",
            "(fn [p] (if (= p.px.x 1) o (if (= p.px.y 1) o o)))",
        ] {
            let text = format!("{DEFOPS}(let [o {outside}] (generate (vox 40 3 10) {delegate}))");
            for ((_, texels), value) in rasters(&text, Size::Without).iter().zip(&alone) {
                assert!(texels.iter().all(|texel| *texel == bits(value)), "{text}");
            }
        }
    }
}

/// The size of a raster is the size it was generated with.
#[test]
fn a_raster_has_the_size_it_is_generated_with() {
    for size in ["(rel 1.0)", "(rel 0.3)", "(vox 2 -1 3)"] {
        let given = sides(size, Size::Of(7, 5));
        for around in ["(size-of RASTER)", "(let [r RASTER] (size-of r))"] {
            let text = around.replace("RASTER", &format!("(generate {size} (fn [p] true))"));
            assert_eq!(sides(&text, Size::Of(7, 5)), given, "{text}");
        }
        let text = format!("(generate {size} (fn [p] 1))");
        let raster = &rasters(&text, Size::Of(7, 5))[0];
        assert_eq!(raster.0, given, "{text}");
        assert_eq!(
            raster.1.len() as u32,
            given.iter().product::<u32>(),
            "{text}"
        );
    }
}

/// RASTER-16, FAIL-38: rasters of one size give the same, whether the text shows that or only the tick, as long as
/// nothing keeps a value that two different sizes would take away.
#[test]
fn a_size_that_only_the_tick_shows_changes_nothing() {
    let of = |side: &str, body: &str| {
        format!(
            "(let [t (+ (prev t 0) 1)\n\
             \x20     r (fill (pixels 2 1) 1.0)\n\
             \x20     s (fill (pixels {side} 1) (float t))]\n  {body})"
        )
    };
    for body in [
        "(+ r s)",
        "(mean (+ r s) :else 0.0)",
        "(for-each [x [1.0 2.0]] (+ x (mean (* r s) :else 0.0)))",
        "(let [f (fn [x] (+ x (mean (+ r s) :else 0.0)))] (f 1.0))",
    ] {
        let known = values(&of("2", body), Size::Unknown);
        let shown = values(&of("(if (< t 9) 2 1)", body), Size::Unknown);
        assert_eq!(shown, known, "{body}");
    }
}
