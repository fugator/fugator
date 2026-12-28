//! Relations between native operators and what a program can write instead (`89-native`; AGENTS.md rule 30): `delay` beside
//! steps back with `prev`, and an operator that a `defnative` declares beside a `defop` with the same signature. What a
//! program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 12;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::of_block(text, TICKS))
}

/// What each tick gives, by what is shown, so that 0.0 and -0.0 are two; a panic where there are no values.
fn values(text: &str) -> Vec<String> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("{text}\nno values: {outcome:?}");
    };
    let value = |t: fugator::Tick| t.value.expect("main has an expression");
    let shown = |value: Value| format!("{value:?}");
    ticks.into_iter().map(value).map(shown).collect()
}

/// A program over the number of its tick, which begins with 1.
fn over_ticks(body: &str) -> String {
    format!("(let [t (+ (prev t 0) 1)]\n  {body})")
}

/// Values that change over the ticks, of more than one kind.
const GIVEN: &[&str] = &[
    "7",
    "(* 0.5 (float t))",
    "[t (/ t 2)]",
    "(if (< (mod t 5) 3) (Some t) (None))",
    "(generate (pixels 2 1) (fn [p] (+ (float t) p.uv.x)))",
    "(let [n (+ (* 2 (prev n 1)) t)] n)",
];

/// Contexts that end or begin at different ticks (NATIVE-08), and run in each tick between.
const PLACES: &[&str] = &[
    "HERE",
    "(reset-when (= (mod t 5) 2) HERE)",
    "(for-each [k (range (+ 1 (mod t 3)))] HERE)",
    "(for-each [k [t 1 (- t 1)] :key k] HERE)",
];

/// Contexts that rest in some ticks: the next activation is as long as the ticks since the one before.
const RESTING: &[&str] = &[
    "[(if (< (mod t 5) 3) [HERE] [])]",
    "(every-when (< (mod t 3) 2) HERE)",
];

/// Whether both give the same in each tick, wherever they stand.
fn same_at(places: &[&str], one: &str, other: &str) {
    for place in places {
        let [one, other] = [one, other].map(|of| over_ticks(&place.replace("HERE", of)));
        assert_eq!(values(&one), values(&other), "{one}\n{other}");
    }
}

/// So many activations before, or the first one where there were fewer.
fn back(value: &str, count: usize) -> String {
    let steps = (0..count).map(|k| format!(" b{} (prev b{k} b{k})", k + 1));
    format!(
        "(let [b0 {value}{}] b{count})",
        steps.collect::<Vec<_>>().concat()
    )
}

/// NATIVE-06 to NATIVE-08: where each tick is as long as the others and each is an activation, a delay goes back a fixed
/// number of them; of two whose age is as near, to the older one.
#[test]
fn a_delay_goes_back_as_many_activations_as_fit_its_time() {
    for value in GIVEN {
        for count in [0, 1, 2, 4] {
            // A tick of `main` is a 60th of a second long.
            for off in [-0.49, 0.0, 0.49] {
                let seconds = ((count as f32 + off) / 60.0).max(0.0);
                same_at(
                    PLACES,
                    &format!("(delay {value} {seconds:?})"),
                    &back(value, count),
                );
            }
        }
    }
}

/// NATIVE-13: behind `:max` the time may be any expression, and is never more than what stands there.
#[test]
fn a_time_beyond_the_most_is_the_most() {
    for (value, places) in GIVEN.iter().flat_map(|of| [(of, PLACES), (of, RESTING)]) {
        for most in ["0.01", "0.034", "0.07"] {
            for time in [most, "1000000.0", "(+ 1.0 (float t))"] {
                same_at(
                    places,
                    &format!("(delay {value} {time} :max {most})"),
                    &format!("(delay {value} {most})"),
                );
            }
            // Within the most it is as with that time alone, whichever it is in this tick.
            same_at(
                places,
                &format!("(delay {value} (if (< (mod t 4) 2) 0.0 {most}) :max {most})"),
                &format!("(let [x {value} y (delay x {most})] (if (< (mod t 4) 2) x y))"),
            );
        }
    }
}

/// NATIVE-15 to NATIVE-17: over a swap that makes the time shorter, and one that makes it longer again, a delay goes on
/// with what it still holds. So it gives what one gives that had the shorter time from the first tick on, and later what
/// one gives that began with what is left; none of it is a loss.
#[test]
fn a_delay_goes_on_with_what_it_holds() {
    for value in GIVEN {
        let program = |time: &str| over_ticks(&format!("(delay {value} {time})"));
        let [long, short] = ["0.1", "0.034"].map(program);
        let swapped = format!("{long}\n;; === swap 7\n{short}\n;; === swap 9\n{long}");
        let [with, long, short] = [swapped, long, short].map(|text| values(&text));
        assert_eq!(with[..7], long[..7], "{value}");
        assert_eq!(with[7..9], short[7..9], "{value}");
        // The long one goes back six ticks, but not beyond the oldest value that the short one has left: that of two ticks
        // before the swap. At each tick the short one gives the value of two ticks before.
        for (tick, now) in with.iter().enumerate().skip(9) {
            assert_eq!(*now, short[(tick - 4).max(8)], "{value} {tick}");
        }
    }
}

/// NATIVE-06: it may stand in every element of a long list; each holds only its own.
#[test]
fn each_of_many_elements_has_its_own() {
    let listed = |element: &str| {
        let of = format!("(for-each [k (range 6000)] {element})");
        values(&over_ticks(&format!("(last {of})")))
    };
    assert_eq!(listed("(delay k 0.05)"), listed("k"));
}

/// What a signature says beside the name: the parameters, the type that it gives, and how a call may be wrong or right.
const SIGNATURES: &[(&str, &[&str])] = &[
    (
        "[(x Float)] -> Float",
        &[
            "(f 1.0)",
            "(f 1)",
            "(f true)",
            "(f)",
            "(f 1.0 2.0)",
            "(f x)",
            "(f _)",
            "(f f)",
            "(f (f (seconds now)))",
            "(+ (f 1.0) 1)",
            "(for-each [k [1.0 2.0]] (f k))",
            "(let [g f] (g 1.0))",
            "(let [f 1] (f 1.0))",
            "(fold f 0.0 [1.0])",
            "(filter [1.0] f)",
            "(1.0 |> f)",
            "(|> 1.0 (f 2.0))",
            "(|> 1.0 f)",
            "(f 1.0 :x 2.0)",
            "f",
        ],
    ),
    (
        "[(x a) (g (Fn [a] Int)) :n (n Int :default 2)] -> (List a)",
        &[
            "(f 1 (fn [k] k))",
            "(f 1 (fn [k] 0.5))",
            "(f 1.0 (fn [k] 1) :n 3)",
            "(f 1.0 (fn [k] 1) :n 0.5)",
            "(f 1.0 (fn [k] 1) :m 3)",
            "(f 1.0 :n 3 (fn [k] 1))",
            "(first (f true (fn [k] 1)))",
            "(+ 1 (f true (fn [k] 1)))",
        ],
    ),
    ("[(x Flaot)] -> Float", &["(f 1.0)"]),
    ("[(x Float) (x Int)] -> Float", &["(f 1.0 1)"]),
    ("[x] -> Float", &["(f 1.0)"]),
    ("[(x Float)] -> Nope", &["(f 1.0)"]),
];

/// The codes and the lines of what is found.
fn found(text: &str) -> Vec<(String, u32)> {
    let (Outcome::Error { findings }
    | Outcome::Values { findings, .. }
    | Outcome::Stop { findings, .. }) = answer(text);
    let found = findings.into_iter().map(|of| (of.code, of.line));
    found.collect()
}

/// NATIVE-22, NATIVE-23: what is wrong with the signature of a `defnative`, or with a call or a use of its name, is what is
/// wrong with those of a `defop`. The body of that one is a hole, of which nothing is said either.
#[test]
fn it_is_called_like_a_defop() {
    for (signature, calls) in SIGNATURES {
        for call in *calls {
            for place in ["CALL\nDEFINED", "DEFINED\nCALL", "DEFINED\nDEFINED\nCALL"] {
                let place = place.replace("CALL", call);
                let native = "(defnative f SIGNATURE :crate \"a\" :symbol \"f\" :total :small)";
                let [native, defop] = [native, "(defop f SIGNATURE _)"].map(|defined| {
                    place.replace("DEFINED", &defined.replace("SIGNATURE", signature))
                });
                assert_eq!(found(&native), found(&defop), "{native}");
            }
        }
    }
}

/// DEFOP-32, NATIVE-23: a `defnative` is a step of a chain as little as a `defop` is, whatever stands in it.
#[test]
fn it_is_no_step_of_a_chain() {
    for form in [
        "",
        "f [(x Float)] -> Float",
        "f [(x Float)] -> Float :crate \"a\" :symbol \"f\"",
        "f [(x Float)] -> Float :crate \"a\" :symbol",
    ] {
        for place in [
            "(|> 1.0 STEP)",
            "(let [y 2.0] (|> y STEP (+ 1.0)))",
            "(let [f (fn [x] (|> x STEP))] (f 1.0))",
        ] {
            let with = |form: &str| found(&place.replace("STEP", form));
            let defop = match form {
                "" => "(defop)",
                _ => "(defop f [(x Float)] -> Float x)",
            };
            assert_eq!(
                with(&format!("(defnative {form})")),
                with(defop),
                "{place}: {form}"
            );
        }
    }
}

/// NATIVE-37, ADR-0010: a program with one has no value, also where nothing calls it; and no options, however
/// they are written, end the engine.
#[test]
fn the_code_of_another_language_does_not_run() {
    let words = [
        ":crate \"a\"",
        ":symbol \"f\"",
        ":wasm \"a\"",
        ":export \"f\"",
        ":state :opaque",
        ":snapshot",
        ":deterministic",
        ":pure",
        ":total",
        ":small",
        ":domain :gpu",
        ":state",
        ":domain :cpu",
        ":crate",
        "(f 1.0)",
        "[",
    ];
    for a in words {
        for b in words {
            for c in words {
                let options = format!("{a} {b} {c}");
                for rest in ["(f 1.0)", "1.0"] {
                    let text = format!("(defnative f [(x Float)] -> Float {options})\n{rest}");
                    let outcome = answer(&text);
                    assert!(!matches!(outcome, Outcome::Values { .. }), "{text}");
                }
            }
        }
    }
}

/// LET-08, NATIVE-23: the word is no core form. Where a program names something else with it, a part of a case, a field, a
/// port, a parameter or what a `let` binds, it says what it says with any other word.
#[test]
fn its_word_names_something_else_like_any_other() {
    for text in [
        "(defenum E (A) (B (WORD Int)))\n(match (B 1) ((A) 0) ((B WORD) (+ WORD 1)))",
        "(defrecord R (WORD Int))\n(let [r (R :WORD 1)] (+ r.WORD 1))",
        "(defisland i :tick 60 :out [(x Int :init 0) (WORD Int :init 0)] (send 1 -> x))\n(port i x)",
        "(defop f [(WORD Float)] -> Float (+ WORD 1.0))\n(f 2.0)",
        "(let [WORD (fn [x] (+ x 1))] (WORD 2))",
        "(let [[WORD n] (pair 1 2)] (+ WORD n))",
        "(for-each [WORD [1 2]] (+ WORD 1))",
        "(definterface I [t] (m [(x t)] -> Int))\n(instance I Int (m [WORD] (+ WORD 1)))\n(m 2)",
        "(defop f [(x (WORD))] -> Float 1.0)\n1",
        "(let [WORD] (WORD))",
    ] {
        let of = |word: &str| answer(&text.replace("WORD", word));
        assert_eq!(of("defnative"), of("wort"), "{text}");
    }
}
