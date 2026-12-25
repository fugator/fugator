//! Relations between the answers to programs with the functions over text (AGENTS.md rule 30). What such a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 5;

/// Texts with letters, numbers, white space, signs of several characters and nothing.
const TEXTS: &[&str] = &[
    "",
    "a",
    "a,b",
    ",a,,b,",
    " a  b ",
    "ä☃1",
    "e\u{301}, 🇩🇪",
    "Σς ß",
    "👩‍🚀,x",
];

/// Values with a text, one of each type that the engine has.
const VALUES: &[&str] = &[
    "\"a b\"",
    "-7",
    "2147483647",
    "0.1",
    "-0.0",
    "16777216.0",
    "true",
    ":rot",
    "(Gruen)",
    "(count [1 2])",
    "(let [n (+ (prev n 0) 1)] n)",
];

fn answer(text: &str) -> Outcome {
    let text = format!("(defenum Farbe (Rot) (Gruen)) {text}");
    run(&Program::new(&text), &Recording::ticks(TICKS))
}

/// The values of the ticks.
fn values(text: &str) -> Vec<Value> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    assert_eq!(ticks.len(), TICKS);
    ticks.into_iter().filter_map(|t| t.value).collect()
}

fn holds(text: &str) {
    for value in values(text) {
        assert_eq!(value, Value::Bool(true), "{text}");
    }
}

/// TEXT-06, TEXT-08, TEXT-12, TEXT-23: `str` hangs the texts of its arguments together, and so does a `format` with a
/// place for each and a `join` with nothing between them.
#[test]
fn a_str_is_its_parts() {
    for a in VALUES {
        holds(&format!("(= (str (str {a})) (str {a}))"));
        for b in VALUES {
            let both = format!("(str {a} {b})");
            holds(&format!("(= {both} (str (str {a}) (str {b})))"));
            holds(&format!("(= {both} (format \"{{}}{{}}\" {a} {b}))"));
            holds(&format!("(= {both} (join [(str {a}) (str {b})] \"\"))"));
            holds(&format!("(starts-with? {both} (str {a}))"));
        }
    }
}

/// TEXT-16, TEXT-37: at a place for a rounded number and at one for digits the numbers from outside are taken lane by
/// lane, as one after another.
#[test]
fn a_format_takes_each_element_for_itself() {
    let each = "(for-each [n [1 2 -3]] (format \"{:03}|{:.1}\" n (/ (float n) 4.0)))";
    let alone = [1, 2, -3].map(|n| format!("(format \"{{:03}}|{{:.1}}\" {n} (/ (float {n}) 4.0))"));
    holds(&format!(
        "(= (join {each} \",\") (join [{}] \",\"))",
        alone.join(" ")
    ));
}

/// TEXT-23, TEXT-24, TEXT-25: a `join` with what a `split` parted the text at is the text.
#[test]
fn a_split_and_a_join_undo_each_other() {
    for s in TEXTS {
        for t in ["", ",", " ", "a", ",,"] {
            holds(&format!(
                "(= (join (split \"{s}\" \"{t}\") \"{t}\") \"{s}\")"
            ));
        }
    }
}

/// TEXT-29, TEXT-30, TEXT-34: the signs of a text one after another are the text, there are as many as `graphemes`
/// says, and without the last one there is one less.
#[test]
fn the_signs_of_a_text_are_the_text() {
    for s in TEXTS {
        holds(&format!("(= (join (chars \"{s}\") \"\") \"{s}\")"));
        holds(&format!("(= (count (chars \"{s}\")) (graphemes \"{s}\"))"));
        let without = format!("(drop-last-grapheme \"{s}\")");
        holds(&format!(
            "(= (graphemes {without}) (max 0 (- (graphemes \"{s}\") 1)))"
        ));
        holds(&format!("(starts-with? \"{s}\" {without})"));
    }
}

/// TEXT-21, TEXT-22, TEXT-36: what is done twice is as done once.
#[test]
fn a_second_time_changes_nothing() {
    for of in ["upper", "lower", "trim"] {
        for s in TEXTS {
            holds(&format!("(= ({of} ({of} \"{s}\")) ({of} \"{s}\"))"));
        }
    }
}

/// TEXT-26 to TEXT-28: a number is read as it stands in a program, white space beside it counts for nothing, the
/// text of a number gives it back (TEXT-09), and an `Int` is also a `Float`. A text without a number and one with a
/// number that is too large are the same as an empty one.
#[test]
fn a_number_comes_back_from_its_text() {
    let ints = ["0", "-0", "007", "-12", "2147483647", "-2147483648"];
    let floats = [
        "0.1",
        "-0.0",
        "1.50",
        "16777217.0",
        "0.00000001",
        "340282350000000000000000000000000000000.0",
    ];
    for (of, numbers) in [("int", &ints[..]), ("float", &floats[..])] {
        for n in numbers {
            holds(&format!("(= (parse-{of} \"{n}\") (Some {n}))"));
            holds(&format!("(= (parse-{of} \" {n}\r\n\") (Some {n}))"));
            holds(&format!("(= (parse-{of} (str {n})) (Some {n}))"));
        }
    }
    for n in &ints[2..4] {
        holds(&format!("(= (parse-float \"{n}\") (Some (float {n})))"));
    }
    for s in TEXTS.iter().chain(&[
        "-", ".5", "5.", "+5", "1e5", "1_0", "٣", "NaN", "inf", "- 1", "1 2",
    ]) {
        holds(&format!("(= (parse-int \"{s}\") (parse-int \"\"))"));
        holds(&format!("(= (parse-float \"{s}\") (parse-float \"\"))"));
    }
    for beyond in ["2147483648", "-2147483649", "0.5"] {
        holds(&format!("(= (parse-int \"{beyond}\") (parse-int \"\"))"));
    }
    let beyond = "340282356779733661637539395458142568448";
    holds(&format!(
        "(= (parse-float \"{beyond}\") (parse-float \"\"))"
    ));
}

/// TEXT-07, TEXT-14: `str` and `format` refuse the same values, and one wrong brace is as wrong as another.
#[test]
fn what_is_wrong_in_one_way_is_wrong_in_the_other() {
    let findings = |text: &str| match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("no error for {text}: {other:?}"),
    };
    for value in [
        "[1]",
        "[\"a\"]",
        "(vec2 1.0 2.0)",
        "(fn [x] x)",
        "(rel 1.0)",
    ] {
        let alone = findings(&format!("(str {value})"));
        let inside = findings(&format!("(format \"{{}}\" {value})"));
        assert_eq!(alone, inside, "{value}");
    }
    let of_a_brace = findings("(format \"{\" 1)");
    for wrong in ["}", "{x}", "{:.10}", "{:00}"] {
        assert_eq!(findings(&format!("(format \"{wrong}\" 1)")), of_a_brace);
    }
}

/// The reason to stop at a program of so many ticks.
fn stop(text: &str, ticks: usize) -> String {
    match run(&Program::new(text), &Recording::ticks(ticks)) {
        Outcome::Stop { reason, .. } => reason,
        _ => panic!("no stop for {text}"),
    }
}

/// ADR-0053 sentence 5: a text that doubles in every tick comes to a limit of the engine and not to the end of the
/// memory.
#[test]
fn a_text_that_grows_comes_to_a_limit() {
    for step in ["(str x x)", "(join [x x] \"-\")", "(format \"{}{}\" x x)"] {
        let text = format!("(graphemes (let [x (prev s \"ab\") s {step}] s))");
        let reason = stop(&text, 40);
        assert_eq!(reason, "more elements than the engine counts", "{text}");
    }
}

/// ADR-0053 sentence 5: also what holds a long text once for each element, or goes through it for each.
#[test]
fn a_long_text_for_each_element_comes_to_a_limit() {
    for (each, reason) in [
        ("(str s i)", "more elements than the engine counts"),
        ("(id-of s i)", "more elements than the engine counts"),
        ("(new-id s i)", "more elements than the engine counts"),
        ("(hash s i)", "more steps than the engine counts"),
        ("(hash-float s i)", "more steps than the engine counts"),
        ("(random s i)", "more steps than the engine counts"),
        ("(graphemes s)", "more steps than the engine counts"),
        ("(starts-with? s s)", "more steps than the engine counts"),
        ("(parse-int s)", "more steps than the engine counts"),
        ("(parse-float s)", "more steps than the engine counts"),
        ("{s i}", "more steps than the engine counts"),
        ("(put {\"a\" 1} s i)", "more steps than the engine counts"),
        (
            "(from-entries [(pair s i)])",
            "more steps than the engine counts",
        ),
        ("(get {\"a\" 1} s)", "more steps than the engine counts"),
        (
            "(group-by [i] (fn [k] s))",
            "more steps than the engine counts",
        ),
        ("(hash (pair s i))", "more steps than the engine counts"),
        (
            "(= (pair s i) (pair s i))",
            "more steps than the engine counts",
        ),
    ] {
        // In the tick in which the text has four million bytes.
        let last = format!("(count (for-each [i (range 30000)] {each}))");
        let text = format!(
            "(let [t (+ (prev t 0) 1) x (prev s \"ab\") s (if (< t 22) (str x x) x)] \
             (if (< t 22) 0 {last}))"
        );
        assert_eq!(stop(&text, 22), reason, "{each}");
    }
}

/// ADR-0053 sentence 5, EACH-03: over events each of them has its text.
#[test]
fn a_long_text_for_each_event_comes_to_a_limit() {
    let text = "(defisland a :tick 60 :out [(o (Events Int))] \
                  (for-each [i (range 3000)] (send i -> o)))\n\
                (let [t (+ (prev t 0) 1) x (prev s \"ab\") s (if (< t 22) (str x x) x)] \
                  (if (< t 22) 0 (count (for-each [e (port a o)] s))))";
    assert_eq!(stop(text, 40), "more elements than the engine counts");
}
