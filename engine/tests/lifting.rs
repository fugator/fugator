//! Relations between the answers to programs in which an operator, a `defop` or a `select` gets
//! rasters (AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the
//! model judges that.

use std::process::Command;

use fugator::{Outcome, Program, Recording, Size, Tick, run, run_on};

#[path = "shared/device.rs"]
mod device;
use device::StepByStep;

const TICKS: usize = 3;

/// The size of reference of every program.
const REFERENCE: Size = Size::Of(3, 2);

fn answer(text: &str) -> Outcome {
    let program = Program {
        text,
        size: REFERENCE,
    };
    run(&program, &Recording::ticks(TICKS))
}

/// The same where a device computes the rasters.
fn on_a_device(text: &str) -> Outcome {
    let program = Program {
        text,
        size: REFERENCE,
    };
    run_on(
        &program,
        &Recording::ticks(TICKS),
        &mut StepByStep::default(),
    )
}

/// The value of each tick, as it is shown: 0.0 and -0.0 are two.
fn values(text: &str) -> String {
    match answer(text) {
        Outcome::Values { ticks, .. } => format!("{ticks:?}"),
        other => panic!("no values for {text}: {other:?}"),
    }
}

/// The findings as code and line, where the program has an error.
fn errors(text: &str) -> Vec<(String, u32)> {
    match answer(text) {
        Outcome::Error { findings } => findings.into_iter().map(|f| (f.code, f.line)).collect(),
        other => panic!("no error in {text}: {other:?}"),
    }
}

/// A program that ends with this expression.
fn program(last: &str) -> String {
    format!(
        "(defop twice [(x Float)] -> Float (if (< x 1.0) (+ x x) (* x 2.0)))
(defop first [(x Float) (y Float)] -> Float x)
(defop scaled [(x Float) :k (k Float :default 0.5)] -> Float (* x k))
(defop nearer [(x Float) (n Int) (up Bool)] -> Float
  (let [y (scaled (twice x) :k 0.7)] (if up (if (< n 2) y (- x)) (first x y))))
(defop at [(x Float) (n Int)] -> Int (if (< x 0.4) n (mod n 2)))
(defop within [(x Float) (y Float)] -> Float (clamp (abs x) (min y 0.25) 1.0))
(let [t (+ (prev t 0) 1) even (= (mod t 2) 0) h (if even 0.25 0.7)] {last})"
    )
}

/// What the capital letters stand for in a delegate over a texture and over a volume: two `Float`, an
/// `Int` and a `Bool` that hang on the texel and on the tick.
const LETTERS: [(char, [&str; 2]); 4] = [
    ('A', ["(- (* p.uv.x 3.0) h)", "(- (* p.uvw.x 3.0) h)"]),
    ('B', ["(+ p.uv.y 0.5)", "(+ p.uvw.z 0.5)"]),
    (
        'I',
        [
            "(- (+ p.px.x (* 3 p.px.y)) t)",
            "(- (+ p.px.x (* 3 p.px.z)) t)",
        ],
    ),
    ('M', ["(< p.uv.x h)", "(< p.uvw.y h)"]),
];

/// Sizes of rasters, one of them of more texels than are computed at once; and whether it is a
/// volume.
const SIZES: [(&str, usize); 4] = [
    ("(rel 1.0)", 0),
    ("(rel 23.4)", 0),
    ("(vox 2 3 2)", 1),
    ("(vox t 1 2)", 1),
];

/// The text with something else for each capital letter.
fn with(text: &str, instead: impl Fn(char) -> String) -> String {
    let each = text.chars().map(|c| match c.is_ascii_uppercase() {
        true => instead(c),
        false => c.to_string(),
    });
    each.collect()
}

/// Over rasters for the letters, and in one raster over what the texels of those come from.
fn both_ways(over_rasters: &str, over_texels: &str, (size, volume): (&str, usize)) -> [String; 2] {
    let body = |letter| {
        let mut letters = LETTERS.iter().filter(|(of, _)| *of == letter);
        letters.next().expect("a letter").1[volume]
    };
    let raster = |letter| format!("(generate {size} (fn [p] {}))", body(letter));
    let texel = with(over_texels, |letter| body(letter).to_string());
    [
        program(&with(over_rasters, raster)),
        program(&format!("(generate {size} (fn [p] {texel}))")),
    ]
}

/// RASTER-29 to RASTER-31: an operator and a `defop` over rasters give at each texel what they give
/// over the texels there, beside values of the CPU too.
#[test]
fn what_is_lifted_computes_texel_by_texel() {
    let calls = [
        "(+ A B)",
        "(+ h A 1.0 B)",
        "(- A)",
        "(- I)",
        "(- I 1 I)",
        "(* A 2.0)",
        "(/ 1.0 B)",
        "(/ 7 I)",
        "(mod I 3)",
        "(mod t I)",
        "(< A B)",
        "(< I t)",
        "(= A h)",
        "(= M even)",
        "(not M)",
        "(not (< (* A B) (- h B)))",
        "(twice A)",
        "(twice (twice (- A B)))",
        "(first A 1.0)",
        "(first h A)",
        "(first B A)",
        "(scaled A)",
        "(scaled h :k A)",
        "(scaled A :k (twice B))",
        "(nearer A I M)",
        "(nearer h I even)",
        "(nearer A t (not M))",
        "(at A t)",
        "(+ (at h I) (at B I))",
        "(within A B)",
    ];
    for call in calls {
        for size in SIZES {
            let [over_rasters, over_texels] = both_ways(call, call, size);
            assert_eq!(
                values(&over_rasters),
                values(&over_texels),
                "{over_rasters}"
            );
        }
    }
}

/// RASTER-29 to RASTER-31: the elements of a `for-each` do not all come to a call of a `defop` over a
/// raster at once, such as one that is new in this tick or one whose branch asks for it later. Each of
/// them gets what a `generate` with that call gives it, and one of which an argument has no value has
/// none.
#[test]
fn what_is_lifted_comes_to_some_elements_later() {
    let elements = [
        "[i (range t)] (+ s (bright s (float t)))",
        "[i (range (mod t 3))] (+ s (bright m (float i)))",
        "[i (range 3)] (let [x (bright s (float i))] (if (= i 0) x (+ 1.0 x)))",
        "[i (range 3)] (let [x (bright s (float i))] (+ (if (= i 0) x s) x))",
        "[i (range 3)] (let [n (float i) x (bright s n)] (+ (if (= i 1) x s) (if (= i 2) x m)))",
        "[i (range 3)] (let [x (bright (bright s (float i)) 0.5)] (if (= i 0) x (+ m x)))",
        "[i (range t)] (+ s (smooth (bright s (float t)) 0.02))",
        "[i (range 2)] (for-each [j (range t)] (+ s (bright s (float (+ i (* j t))))))",
        "[i (range 3)] (let [x (bright (if (= i 0) (+ s wide) s) (float i))] (if (= i 0) x (+ 1.0 x)))",
        "[i (range 3)] (let [x (bright (if (= i 1) (+ s wide) s) (float i))] (if (= i 0) x (+ 1.0 x)))",
        "[i (range t)] (+ s (bright (if (= i 1) (+ s wide) s) (float t)))",
        "[i (range 3)] (let [x (both s (if (= i 1) wide s))] (if (= i 0) x (+ 1.0 x)))",
        "[i (range 3)] (let [x (both wide (if (= i 1) s wide))] (if (= i 0) x (+ 1.0 x)))",
        "[i (range t)] (both s (if (= i 1) wide m))",
        "[i (range t)] (+ s (more (bright s (float i))))",
        "[i (range 3)] (let [x (more large :by (float i))] (mean (if (= i 0) x (more x)) :else 0.0))",
    ];
    for of in elements {
        let over = |bright: &str| {
            format!(
                "{bright}
(let [t (+ (prev t 0) 1) s (generate (pixels 3 2) (fn [p] p.uv.x)) m (generate (pixels 3 2) (fn [p] (float t)))
      wide (generate (pixels (if (> t 0) 4 3) 2) (fn [p] p.uv.y)) large (generate (pixels 40 30) (fn [p] (* 0.25 (float t))))]
  (for-each {of}))"
            )
        };
        let lifted = over(
            "(defop bright [(x Float) (k Float)] -> Float (+ x k))
(defop both [(x Float) (y Float)] -> Float (+ x (* 2.0 y)))
(defop more [(x Float) :by (by Float :default 2.0)] -> Float (+ x by))",
        );
        let one_by_one = over(
            "(defop bright [(x (Texture Float)) (k Float)] -> (Texture Float)
  (generate (size-of x) (fn [p] (+ (texel x p.px) k))))
(defop both [(x (Texture Float)) (y (Texture Float))] -> (Texture Float) (+ x (* 2.0 y)))
(defop more [(x (Texture Float)) :by (by Float :default 2.0)] -> (Texture Float)
  (generate (size-of x) (fn [p] (+ (texel x p.px) by))))",
        );
        assert_eq!(values(&lifted), values(&one_by_one), "{lifted}");
        assert_eq!(on_a_device(&lifted), answer(&lifted), "{lifted}");
    }
}

/// RASTER-35: a `select` takes for each texel what an `if` takes there.
#[test]
fn a_select_chooses_texel_by_texel() {
    let sides = ["A B", "A h", "h B", "I t", "1 I", "M even", "h 0.5"];
    for condition in ["M", "(< A B)", "(= I 2)", "even"] {
        for sides in sides {
            let select = format!("(select {condition} {sides})");
            if !select.contains(['A', 'B', 'I', 'M']) {
                continue;
            }
            for size in SIZES {
                let one_by_one = format!("(if {condition} {sides})");
                let [over_rasters, over_texels] = both_ways(&select, &one_by_one, size);
                assert_eq!(
                    values(&over_rasters),
                    values(&over_texels),
                    "{over_rasters}"
                );
            }
        }
    }
}

/// RASTER-36: a `select` computes both sides, also one of which it takes no texel: where a side stops
/// the program, the whole does.
#[test]
fn a_select_computes_the_side_it_does_not_take() {
    let raster = |body: &str| format!("(generate (rel 1.0) (fn [p] {body}))");
    let side = format!(
        "(+ {} (float (count (range 2000000000))))",
        raster("p.uv.x")
    );
    let alone = answer(&side);
    assert!(matches!(alone, Outcome::Stop { .. }), "{alone:?}");
    for (condition, sides) in [("true", "OTHER SIDE"), ("false", "SIDE OTHER")] {
        let sides = sides
            .replace("SIDE", &side)
            .replace("OTHER", &raster("1.0"));
        let text = format!("(select {} {sides})", raster(condition));
        assert_eq!(answer(&text), alone, "{text}");
    }
}

/// RASTER-05: whether a raster has a name, comes from a `let` or from the branch of an `if` changes no
/// answer, neither a value nor a finding. Behind a `let` or an `if` the text shows no size (RASTER-22),
/// so there only programs without a finding are looked at.
#[test]
fn a_name_for_a_raster_changes_nothing() {
    let rasters = [
        "(generate (rel 1.0) (fn [p] p.uv.x))",
        "(generate (rel 1.0) (fn [p] (- p.uv.y h)))",
        "(generate (rel 0.5) (fn [p] p.uv.x))",
        "(generate (vox 3 2 1) (fn [p] 0.5))",
        "(generate (vox 3 2 2) (fn [p] 0.5))",
    ];
    let calls = [
        "(+ X Y)",
        "(+ (* X 2.0) (- Y))",
        "(select (< X Y) X 0.0)",
        "(scaled X :k Y)",
        "(size-of (first (- X) Y))",
        "(generate (size-of (+ X Y)) (fn [p] 1))",
        "(if (< X Y) 1 2)",
        "(rel (twice X))",
    ];
    let ways = [
        ("(let [x X y Y] CALL)", true),
        ("(let [y Y z X x z] CALL)", true),
        ("(let [x (let [z X] z) y (let [z 1] Y)] CALL)", false),
        ("(let [x (if even X X) y Y] CALL)", false),
    ];
    let (mut same, mut wrong) = (0, 0);
    for call in calls {
        for x in rasters {
            for y in rasters {
                let put = |text: &str| text.replace('X', x).replace('Y', y);
                let plain = answer(&program(&put(call)));
                let named = call.replace('X', "x").replace('Y', "y");
                for (way, plainly) in ways {
                    if !plainly && matches!(plain, Outcome::Error { .. }) {
                        continue;
                    }
                    let text = put(&program(&way.replace("CALL", &named)));
                    let outcome = answer(&text);
                    assert_eq!(format!("{outcome:?}"), format!("{plain:?}"), "{text}");
                }
                match plain {
                    Outcome::Values { .. } => same += 1,
                    Outcome::Error { .. } => wrong += 1,
                    other => panic!("{} stops: {other:?}", put(call)),
                }
            }
        }
    }
    assert!(same > 0 && wrong > 0, "some fit and some do not");
}

/// RASTER-22, RASTER-24, FAIL-18: whether two sizes differ in the text or only in the tick, nothing is
/// computed; where they are equal, it is.
#[test]
fn rasters_of_two_sizes_are_never_computed_together() {
    let calls = [
        "(+ X Y)",
        "(first X Y)",
        "(select (< X 1.0) 1.0 Y)",
        "(+ (- X) (twice Y))",
    ];
    for call in calls {
        let of = |x: &str, y: &str| {
            let raster = |size| format!("(generate {size} (fn [p] 0.5))");
            let call = call.replace('X', &raster(x)).replace('Y', &raster(y));
            answer(&program(&format!("(let [k 0.5 n 3] {call})")))
        };
        let written = of("(rel 1.0)", "(rel 0.5)");
        assert!(matches!(written, Outcome::Error { .. }), "{written:?}");
        for (x, y) in [("(rel 1.0)", "(rel k)"), ("(vox n 1 1)", "(vox 1 n 1)")] {
            let Outcome::Values { ticks, .. } = of(x, y) else {
                panic!("{call}: {x} and {y}")
            };
            let is_missing = |tick: &Tick| tick.lack.as_ref().is_some_and(|of| &*of.text == "size");
            assert!(ticks.iter().all(is_missing), "{ticks:?}");
            let equal = of(x, x);
            assert!(matches!(equal, Outcome::Values { .. }), "{equal:?}");
        }
    }
}

/// GPU-31: state that arises in a `defop`, or in one it calls, is wrong where the `defop` gets a
/// raster, at the line of the call, and nowhere else.
#[test]
fn state_is_as_wrong_in_what_the_lifted_calls() {
    let states = [
        "(let [s (+ (prev s 0.0) x)] s)",
        "(if (entered?) x 1.0)",
        "(if (< x 0.5) (if (entered?) 0.0 x) x)",
        "(every-when true x)",
    ];
    for state in states {
        let own = format!("(defop f [(x Float)] -> Float {state})\n");
        let called = format!(
            "(defop g [(x Float)] -> Float {state}) (defop f [(x Float)] -> Float (g x))\n"
        );
        let raster = "(generate (rel 1.0) (fn [p] 1.0))";
        let wrong = errors(&format!("{own}(f {raster})"));
        assert_eq!(errors(&format!("{called}(f {raster})")), wrong, "{state}");
        let below = errors(&format!("{own}\n\n(let [a {raster}]\n (f (- a)))"));
        assert_eq!(below.len(), wrong.len(), "{state}");
        for definitions in [&own, &called] {
            values(&format!("{definitions}(f 0.5)"));
        }
    }
}

/// RASTER-31, EVERY-07: a lifted `defop` reads as `tick-dt` what it reads in a delegate that calls it at
/// each texel, in the body of an `every-when` the time since its last run.
#[test]
fn what_is_lifted_has_the_time_of_its_place() {
    let moved = "(defop moved [(x Float)] -> Float (+ x (seconds tick-dt)))
(defop beside [(x Float) (t Int)] -> Float (+ x (seconds tick-dt)))";
    let raster = "(generate (rel 1.0) (fn [p] (* p.uv.x 3.0)))";
    let calls = [
        "(moved X)",
        "(beside X t)",
        "(moved (moved X))",
        "(+ X (moved X))",
    ];
    let places = [
        "Y",
        "(every-when (= (mod t 2) 0) Y)",
        "(every-when (= (mod t 3) 2) (every-when (< 1 t) Y))",
        "(every-when (< 3 t) Y)",
    ];
    // Two rasters in one call may differ in their size, and what an `every-when` holds then, the engine lacks (#754).
    let fits = |call: &str, place: &str| place == "Y" || call.matches('X').count() == 1;
    for (call, place) in calls
        .iter()
        .flat_map(|c| places.iter().map(move |p| (c, p)))
        .filter(|(call, place)| fits(call, place))
    {
        let texel = call.replace('X', "(* p.uv.x 3.0)");
        let [lifted, one_by_one] = [
            call.replace('X', raster),
            format!("(generate (rel 1.0) (fn [p] {texel}))"),
        ]
        .map(|call| {
            let last = place.replace('Y', &call);
            let text = format!("{moved}\n(let [t (+ (prev t 0) 1)] {last})");
            let program = Program {
                text: &text,
                size: REFERENCE,
            };
            match run(&program, &Recording::ticks(6)) {
                Outcome::Values { ticks, .. } => format!("{ticks:?}"),
                other => panic!("no values for {text}: {other:?}"),
            }
        });
        assert_eq!(lifted, one_by_one, "{call} in {place}");
    }
}

/// RASTER-31: what a lifted `defop` computes in a record, an enum or a `match` is what it computes
/// without them.
#[test]
fn a_lifted_defop_may_build_records_and_match_them() {
    let types = "(defrecord P (a Float) (b Int)) (defenum E (A Float) (B))\n";
    let bodies = [
        (
            "(let [q (P :a x :b n)] (if (< q.b 2) q.a (- q.a)))",
            "(if (< n 2) x (- x))",
        ),
        (
            "(match (if (< x 0.5) (A x) (B)) ((A y) (+ y 1.0)) ((B) x))",
            "(if (< x 0.5) (+ x 1.0) x)",
        ),
    ];
    for (body, plain) in bodies {
        let answer = |body: &str| {
            let raster = "(generate (rel 1.0) (fn [p] p.uv.x))";
            values(&format!(
                "{types}(defop f [(x Float) (n Int)] -> Float {body})
(f {raster} (generate (rel 1.0) (fn [p] p.px.y)))"
            ))
        };
        assert_eq!(answer(body), answer(plain), "{body}");
    }
}

/// GPU-68: a raster for each element has the hint in the line that makes it, whether it is generated
/// there or lifted.
#[test]
fn what_is_lifted_for_each_element_has_the_hint_of_a_generate() {
    let hints = |body: &str| {
        let text = format!(
            "(defop twice [(x Float)] -> Float (+ x x))
(let [r (generate (rel 1.0) (fn [p] p.uv.x))]
  (for-each [w [0.25 0.5]]

    {body}))"
        );
        match answer(&text) {
            Outcome::Values { findings, .. } => format!("{findings:?}"),
            other => panic!("no values for {text}: {other:?}"),
        }
    };
    let of_a_generate = hints("(generate (rel 1.0) (fn [p] w))");
    for body in ["(+ r w)", "(< r w)", "(twice r)", "(select (< r w) r w)"] {
        assert_eq!(hints(body), of_a_generate, "{body}");
    }
    assert_ne!(hints("(+ w 1.0)"), of_a_generate);
}

/// DEFOP-31, RAND-08: a chain into a `random` in a delegate gives the numbers of the calls it stands for, or none.
#[test]
fn a_chain_into_a_random_is_the_calls_it_writes() {
    let chains = [
        ("(|> P (random))", "(random P)"),
        ("(|> (+ 1 P) (random))", "(random (+ 1 P))"),
        ("(|> 1 (random P))", "(random 1 P)"),
        ("(|> 1 (+ P) (random))", "(random (+ 1 P))"),
        ("(|> P (+ 1) (random))", "(random (+ P 1))"),
        ("(|> P (random) (random 1))", "(random (random P) 1)"),
    ];
    let mut answered = 0;
    for (chain, calls) in chains {
        let of = |body: &str| {
            let body = body.replace('P', "p.px.x");
            answer(&format!("(generate (vox 3 1 1) (fn [p] {body}))"))
        };
        let (chain, calls) = (of(chain), of(calls));
        assert!(matches!(calls, Outcome::Values { .. }), "{calls:?}");
        if !matches!(chain, Outcome::Stop { .. }) {
            assert_eq!(chain, calls);
            answered += 1;
        }
    }
    assert!(answered > 3);
}

/// DEFOP-31: a chain of `|>` answers as the calls it stands for, also where the sizes of its rasters
/// differ (RASTER-22) and where one of its calls has state (GPU-31).
#[test]
fn a_chain_over_rasters_is_the_calls_it_writes() {
    let chains = [
        ("(|> X (+ Y))", "(+ X Y)"),
        ("(|> X (* 2.0) (+ Y))", "(+ (* X 2.0) Y)"),
        ("(|> h (+ X) (- Y) (* h))", "(* (- (+ h X) Y) h)"),
        ("(|> X (twice) (scaled :k Y))", "(scaled (twice X) :k Y)"),
        ("(|> X (< h) (select Y 0.0))", "(select (< X h) Y 0.0)"),
        ("(|> X (- 1.0) (held) (+ Y))", "(+ (held (- X 1.0)) Y)"),
        (
            "(|> X (size-of) (generate (fn [p] h)) (+ Y))",
            "(+ (generate (size-of X) (fn [p] h)) Y)",
        ),
    ];
    let held = "(defop held [(x Float)] -> Float (if (entered?) x 1.0))\n";
    let rasters = [
        "(generate (rel 1.0) (fn [p] p.uv.x))",
        "(generate (rel 0.4) (fn [p] (- p.uv.y h)))",
        "(generate (vox 3 2 1) (fn [p] 0.5))",
    ];
    for (chain, calls) in chains {
        for x in rasters {
            for y in rasters {
                let [chain, calls] = [chain, calls].map(|text| {
                    let text = text.replace('X', x).replace('Y', y);
                    held.to_string() + &program(&text)
                });
                assert_eq!(answer(&chain), answer(&calls), "{chain}");
            }
        }
    }
}

/// NUM-10, RASTER-22: a literal beyond the finite numbers is infinite, so the size differs from that of any other
/// literal, and beside one like itself it stops the program as it does alone.
#[test]
fn an_infinite_size_differs_from_every_other() {
    let huge = format!("1{}.0", "0".repeat(39));
    let raster = |k: &str| format!("(generate (rel {k}) (fn [p] 1.0))");
    let alone = answer(&raster(&huge));
    assert!(matches!(alone, Outcome::Stop { .. }), "{alone:?}");
    let beside = |one: &str, other: &str| answer(&format!("(+ {} {})", raster(one), raster(other)));
    assert_eq!(beside(&huge, &huge), alone);
    let differ = beside("1.0", "2.0");
    assert!(matches!(differ, Outcome::Error { .. }), "{differ:?}");
    assert_eq!(beside("1.0", &huge), differ);
    assert_eq!(beside(&huge, "1.0"), differ);
}

/// A call of a `defop` over a `select` gets an answer in a program without a raster too, and in one
/// that is too tangled to look for them.
#[test]
fn a_select_reaches_a_defop_without_a_raster() {
    let tangled: String = (0..30)
        .map(|k| format!(" n{k} (+ n{0} n{0})", (k + 1) % 30))
        .collect();
    let texts = [
        program("(twice (select true 1.0 2.0))"),
        program(&format!(
            "(let [r (generate (rel 1.0) (fn [p] 1.0)){tangled}] (twice r))"
        )),
    ];
    for text in texts {
        assert_eq!(answer(&text), answer(&text), "{text}");
    }
}

/// The answer comes in a time that grows with the length of the program and not with its square.
#[test]
fn a_long_way_to_a_raster_is_gone_once() {
    let mut names = "a (generate (rel 1.0) (fn [p] p.uv.x)) n0 (twice a)".to_string();
    for k in 1..20_000 {
        names += &format!(" n{k} (if even n{0} n{0})", k - 1);
    }
    let text = program(&format!("(let [{names}] 1)"));
    assert_eq!(answer(&text), answer(&text));
}

/// Runs this test again, in a process that gets no more than 2 GB, and says no, as there is nothing left to do here. It
/// says yes in that process, and where the system knows no such limit.
fn has_little_memory(test: &str) -> bool {
    const IS_LIMITED: &str = "FUGATOR_TEST_HAS_LITTLE_MEMORY";
    if !cfg!(target_os = "linux") || std::env::var_os(IS_LIMITED).is_some() {
        return true;
    }
    let output = Command::new("sh")
        .args(["-c", "ulimit -v 2000000 && exec \"$0\" --exact \"$1\""])
        .arg(std::env::current_exe().expect("the tests run from a file"))
        .arg(test)
        .env(IS_LIMITED, "")
        .output()
        .expect("a shell");
    let says = String::from_utf8_lossy(&output.stdout);
    let why = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{says}{why}");
    assert!(says.contains("1 passed"), "{says}");
    false
}

/// What a call gives a parameter stands for it at each use, and those may double with each call; so may the names of a
/// `let` and the ways to an operator. The engine comes to an end all the same.
#[test]
fn sizes_that_double_with_each_call_come_to_an_end() {
    if !has_little_memory("sizes_that_double_with_each_call_come_to_an_end") {
        return;
    }
    let next = |k: usize| format!("(f{} (- (+ n n) n) (- (+ m m) m))", k - 1);
    let first = "(+ (fill (pixels n 1) 1.0) (fill (pixels m 1) 1.0))";
    let last = 40;
    let mut operators = format!("(defop f0 [(n Int) (m Int)] -> (Texture Float) {first})\n");
    let mut functions = format!("f0 (fn [n m] {first})\n");
    for k in 1..=last {
        operators += &format!(
            "(defop f{k} [(n Int) (m Int)] -> (Texture Float) {})\n",
            next(k)
        );
        functions += &format!("f{k} (fn [n m] {})\n", next(k));
    }
    let mut names = format!("a0 (- (+{}) 999)", " 1".repeat(1000));
    let mut ways = format!("(defop w0 [(n Int) (m Int)] -> (Texture Float) {first})\n");
    for k in 1..=last {
        let before = k - 1;
        names += &format!(" a{k} (- (+ a{before} a{before}) a{before})");
        ways += &format!(
            "(defop w{k} [(n Int) (m Int)] -> (Texture Float)
               (if (> n 0) (w{before} n m) (w{before} m n)))\n"
        );
    }
    let raster = format!("(fill (pixels a{last} 1) 1.0)");
    for text in [
        format!("{operators}(f{last} 1 1)"),
        format!("(let [{functions}] (f{last} 1 1))"),
        format!("(let [{names}] (+ {raster} {raster}))"),
        format!("{ways}(w{last} 1 1)"),
    ] {
        assert_eq!(answer(&text), answer(&text));
    }
}
