//! Relations between the answers to programs with the names of the library that compute with single
//! numbers and `Bool` (AGENTS.md rule 30). What such a program gives is not stated here; the
//! comparison with the model judges that. Most rules of `73-library` say a name by others, and
//! that is what these tests hold.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

/// `Int` from the middle and the ends of the range.
const INTS: &[&str] = &[
    "-2147483648",
    "-2147483647",
    "-7",
    "-1",
    "0",
    "1",
    "7",
    "2147483647",
];

/// `Float` around the whole numbers, halves between two of them, both zeros, and numbers beyond
/// the range of `Int`.
const FLOATS: &[&str] = &[
    "-30000000000.0",
    "-2147483648.0",
    "-2.5",
    "-1.5",
    "-1.0",
    "-0.75",
    "-0.5",
    "-0.0",
    "0.0",
    "0.1",
    "0.5",
    "1.0",
    "1.5",
    "2.5",
    "8388607.5",
    "2147483648.0",
    "30000000000.0",
];

const BOOLS: &[&str] = &["true", "false", "(let [g (not (prev g false))] g)"];

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// The values of the ticks with the bits of each `Float`.
fn bits(text: &str) -> Vec<String> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    ticks
        .iter()
        .map(|t| match t.value {
            Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
            ref other => format!("{other:?}"),
        })
        .collect()
}

/// Each pair of bodies gives the same values where these names are bound to these expressions.
fn same(names: &str, bodies: &[(&str, &str)]) {
    for (left, right) in bodies {
        let of = |body: &str| format!("(let [{names}] {body})");
        assert_eq!(
            bits(&of(left)),
            bits(&of(right)),
            "{names}: {left} and {right}"
        );
    }
}

/// Every three of these.
fn triples(of: &'static [&'static str]) -> impl Iterator<Item = [&'static str; 3]> {
    of.iter().flat_map(move |&a| {
        of.iter()
            .flat_map(move |&b| of.iter().map(move |&c| [a, b, c]))
    })
}

/// LIB-11 to LIB-16: what the rules write for the comparisons and the bounds, over numbers of
/// both types and times and in every order.
#[test]
fn the_comparisons_and_bounds_are_what_their_rules_write() {
    for of in [INTS, FLOATS] {
        for a in of {
            for b in of {
                same(
                    &format!("a {a} b {b}"),
                    &[
                        ("(> a b)", "(< b a)"),
                        ("(<= a b)", "(or (< a b) (= a b))"),
                        ("(>= a b)", "(or (< b a) (= a b))"),
                        ("(min a b)", "(if (< b a) b a)"),
                        ("(max a b)", "(if (< a b) b a)"),
                    ],
                );
            }
        }
    }
    // Times have an order, too (TIME-06).
    for (a, b) in [("(seconds -1)", "tick-dt"), ("now", "(+ now tick-dt)")] {
        for [a, b, c] in [[a, a, b], [a, b, a], [b, a, a], [b, a, b]] {
            same(
                &format!("a {a} b {b} c {c}"),
                &[
                    ("(> a b)", "(< b a)"),
                    ("(<= a b)", "(or (< a b) (= a b))"),
                    ("(>= a b)", "(or (< b a) (= a b))"),
                    ("(- (min a b) c)", "(- (if (< b a) b a) c)"),
                    ("(- (max a b) c)", "(- (if (< a b) b a) c)"),
                    ("(- (clamp a b c) c)", "(- (min (max a b) c) c)"),
                ],
            );
        }
    }
    const FEW: &[&str] = &["-1.5", "-0.0", "0.0", "1.0", "2.5"];
    for [a, b, c] in triples(INTS).chain(triples(FEW)) {
        same(
            &format!("a {a} b {b} c {c}"),
            &[("(clamp a b c)", "(min (max a b) c)")],
        );
    }
}

/// LIB-03 to LIB-06: `and` and `or` over two and three arguments, also where they change from tick
/// to tick.
#[test]
fn and_and_or_go_from_the_left() {
    for [a, b, c] in triples(BOOLS) {
        same(
            &format!("a {a} b {b} c {c}"),
            &[
                ("(and a b)", "(if a b false)"),
                ("(or a b)", "(if a true b)"),
                ("(and a b c)", "(and (and a b) c)"),
                ("(or a b c)", "(or (or a b) c)"),
                ("(not (and a b))", "(or (not a) (not b))"),
            ],
        );
    }
}

/// LIB-05: every argument is computed, so a cell in the second one runs on where the first one
/// decides alone.
#[test]
fn and_and_or_compute_every_argument() {
    let late = "(< 4 (let [n (+ (prev n 0) 1)] n))";
    for (head, first) in [
        ("and", "g"),
        ("or", "g"),
        ("and", "(not g)"),
        ("or", "(not g)"),
    ] {
        same(
            &format!("g (not (prev g false)) late {late}"),
            &[(
                &format!("({head} {first} {late})"),
                &format!("({head} {first} late)"),
            )],
        );
    }
}

/// LIB-09, LIB-18, LIB-19: the magnitude is the number or its negation, and the same for both.
#[test]
fn a_magnitude_is_the_same_for_a_number_and_its_negation() {
    for a in INTS {
        same(
            &format!("a {a}"),
            &[
                ("(abs a)", "(if (< a 0) (- a) a)"),
                ("(abs (- a))", "(abs a)"),
            ],
        );
    }
    for a in FLOATS {
        same(
            &format!("a {a}"),
            &[
                ("(abs (- a))", "(abs a)"),
                ("(* (abs a) (abs a))", "(* a a)"),
                ("(< (abs a) 0.0)", "false"),
                // A sum with a negative zero keeps the sign of a zero.
                ("(+ (abs a) -0.0)", "(abs a)"),
            ],
        );
    }
}

/// LIB-20 to LIB-28: the whole numbers around a `Float`, as `Float` and as `Int`.
#[test]
fn the_whole_numbers_around_a_float_agree() {
    for a in FLOATS {
        same(
            &format!("a {a}"),
            &[
                ("(ceil a)", "(- (floor (- a)))"),
                ("(round a)", "(- (round (- a)))"),
                ("(fract a)", "(- a (floor a))"),
                ("(floor-int a)", "(int (floor a))"),
                ("(ceil-int a)", "(int (ceil a))"),
                ("(round-int a)", "(int (round a))"),
                ("(int a)", "(if (< a 0.0) (ceil-int a) (floor-int a))"),
            ],
        );
        same(
            &format!("a {a}"),
            &[
                ("(and (<= (floor a) a) (<= a (ceil a)))", "true"),
                ("(<= (abs (- a (round a))) 0.5)", "true"),
                ("(and (<= 0.0 (fract a)) (< (fract a) 1.0))", "true"),
                ("(sqrt (* a a))", "(abs a)"),
            ][..if *a == "0.1" { 3 } else { 4 }],
        );
    }
    // LIB-20: the root of a zero is that zero, by IEEE 754 with its sign.
    for a in ["0.0", "-0.0"] {
        same(&format!("a {a}"), &[("(sqrt a)", "a")]);
    }
    // LIB-22: between two whole numbers the even one.
    for n in ["-3", "-2", "-1", "0", "1", "2", "3", "8388606"] {
        same(
            &format!("n {n}"),
            &[
                ("(mod (round-int (+ (float n) 0.5)) 2)", "0"),
                ("(int (float n))", "n"),
                ("(round (float n))", "(float n)"),
            ],
        );
    }
}

/// NUM-08, LIB-17: a literal without a point is a `Float` where one is expected.
#[test]
fn a_literal_without_a_point_becomes_a_float() {
    let with = |body: &str, point: &str| body.replace('#', &format!("3{point}"));
    for body in [
        "(sqrt #)",
        "(floor #)",
        "(ceil #)",
        "(round #)",
        "(fract #)",
        "(int #)",
        "(floor-int #)",
        "(ceil-int #)",
        "(round-int #)",
        "(min # 3.5)",
        "(max 2.5 #)",
        "(clamp 9.5 0 #)",
        "(>= # 3.0)",
        "(mix # 0.5 0.25)",
        "(mix 0.5 1.5 #)",
        "(abs (min # 3.5))",
    ] {
        assert_eq!(bits(&with(body, "")), bits(&with(body, ".0")), "{body}");
    }
}

/// LIB-29 with FADE-18: `mix` step by step, and its ends.
#[test]
fn a_mix_is_computed_step_by_step() {
    const VALUES: &[&str] = &["-1.5", "-0.0", "0.1", "0.7", "100000000.0"];
    for [a, b, w] in triples(VALUES) {
        same(
            &format!("a {a} b {b} w {w}"),
            &[
                ("(mix a b w)", "(+ (* (- 1.0 w) a) (* w b))"),
                ("(= (mix a b 0.0) a)", "true"),
                ("(= (mix a b 1.0) b)", "true"),
            ],
        );
    }
}

/// LIB-11, LIB-18: `>` and `abs` find what `<` and the negation find, over leaves of every kind.
#[test]
fn a_name_said_by_another_has_its_findings() {
    const LEAVES: &[&str] = &[
        "1",
        "2.5",
        "true",
        "\"a\"",
        ":k",
        "(+ 1 true)",
        "(not 1)",
        "08",
    ];
    let of = |text: &str| match answer(text) {
        Outcome::Error { findings } => Some(format!("{findings:?}")),
        Outcome::Values { .. } => Some("values".to_string()),
        Outcome::Stop { .. } => None,
    };
    let mut compared = 0;
    for a in LEAVES {
        for b in LEAVES {
            for (one, other) in [
                (format!("(> {a} {b})"), format!("(< {b} {a})")),
                (format!("(> {a})"), format!("(< {a})")),
                (format!("(abs {a})"), format!("(- {a})")),
            ] {
                if let (Some(x), Some(y)) = (of(&one), of(&other)) {
                    assert_eq!(x, y, "{one} and {other}");
                    compared += 1;
                }
            }
        }
    }
    assert!(compared > 100, "too few were compared: {compared}");
}

/// Each of these names in a `fn` that several lanes of time call gives what it gives in place
/// (FN-01), so its type waits for the argument.
#[test]
fn a_fn_over_a_name_of_the_library_is_that_name() {
    for (head, argument) in [
        ("abs", "(- 3 t)"),
        ("abs", "(- 3.5 (float t))"),
        ("sqrt", "(float t)"),
        ("floor", "(/ (float t) 4.0)"),
        ("ceil", "(/ (float t) 4.0)"),
        ("round", "(/ (float t) 4.0)"),
        ("fract", "(/ (float t) 4.0)"),
        ("floor-int", "(/ (float t) -4.0)"),
        ("ceil-int", "(/ (float t) -4.0)"),
        ("round-int", "(/ (float t) -4.0)"),
        ("int", "(/ (float t) -4.0)"),
        ("float", "(* t t)"),
    ] {
        same(
            "t (+ (prev t 0) 1)",
            &[(
                &format!("(let [f (fn [x] ({head} x))] (f {argument}))"),
                &format!("({head} {argument})"),
            )],
        );
    }
}
