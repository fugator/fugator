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

/// The findings of a program that has an error, by their codes.
fn codes(text: &str) -> Vec<String> {
    let Outcome::Error { findings } = answer(text) else {
        panic!("no error for {text}");
    };
    findings.iter().map(|f| f.code.to_string()).collect()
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

/// TEXT-07, TEXT-13 to TEXT-15: what has no text, a pattern that is no string in the text of the program or has a
/// wrong brace, and a wrong number of arguments are errors.
#[test]
fn what_is_no_text_is_an_error() {
    for (text, code) in [
        ("(str [1])", "E-TYP-09"),
        ("(format \"{}\" [1])", "E-TYP-09"),
        ("(format (str \"a\"))", "E-FORM-03"),
        ("(format \"{\")", "E-FORM-03"),
        ("(format \"{}\")", "E-AUFRUF-01"),
        ("(format \"{{}}\" 1)", "E-AUFRUF-01"),
    ] {
        assert_eq!(codes(text), [code], "{text}");
    }
}

/// ADR-0053 sentence 5: a text that doubles in every tick, or for every element, comes to a limit of the engine and
/// not to the end of the memory.
#[test]
fn a_text_that_grows_comes_to_a_limit() {
    for step in ["(str x x)", "(join [x x] \"-\")", "(format \"{}{}\" x x)"] {
        let text = format!("(graphemes (let [x (prev s \"ab\") s {step}] s))");
        let outcome = run(&Program::new(&text), &Recording::ticks(40));
        let Outcome::Stop { reason, .. } = outcome else {
            panic!("{text}: {outcome:?}");
        };
        assert_eq!(reason, "more elements than the engine counts", "{text}");
    }
}
