//! Relations between the answers to programs with `defop` (AGENTS.md rule 30). What such a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

/// The values of the ticks with the bits of each `Float`; none where there are no values.
fn bits(text: &str) -> Option<Vec<String>> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => Some(
            ticks
                .iter()
                .map(|t| match t.value {
                    Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
                    ref other => format!("{other:?}"),
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Bodies of one result, `Int`, with and without state of their own.
const BODIES: &[&str] = &[
    "7",
    "(+ 1 2)",
    "(prev 1 0)",
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [n (+ (prev n 100) 3)] (* n n))",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
    "(let [g (not (prev g false))] (reset-when g (let [n (+ (prev n 0) 1)] n)))",
    "(let [g (not (prev g false))] (every-when g (let [n (+ (prev n 0) 1)] n)))",
    "(if (entered?) 1 2)",
];

/// Conditions of the caller.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(let [g (not (prev g false))] g)",
    "(let [n (+ (prev n 0) 1)] (= (mod n 3) 0))",
];

fn defined(body: &str) -> String {
    format!("(defop f [] -> Int {body}) ")
}

/// DEFOP-02, DEFOP-03, DEFOP-19: a call gives what the body gives where the call stands, and two
/// calls have cells of their own, as the body written twice has.
#[test]
fn a_call_is_its_body_with_cells_of_its_own() {
    for body in BODIES {
        let alone = bits(body).expect("values");
        let defop = defined(body);
        assert_eq!(bits(&format!("{defop}(f)")), Some(alone), "{body}");
        let twice = bits(&format!("(+ {body} {body})")).expect("values");
        assert_eq!(bits(&format!("{defop}(+ (f) (f))")), Some(twice), "{body}");
    }
}

/// DEFOP-03: a `defop` that calls a `defop` has cells of its own for each of its calls.
#[test]
fn cells_are_found_by_the_way_of_calls() {
    for body in BODIES {
        let twice = bits(&format!("(+ {body} {body})")).expect("values");
        let inner = defined(body);
        let program = format!("{inner}(defop g [] -> Int (f)) (+ (g) (g))");
        assert_eq!(bits(&program), Some(twice), "{body}");
    }
}

/// IF-02, PREV-03, RESET-02, EVERY-02, DEFOP-17: a call in a branch, under `reset-when` and under
/// `every-when` gives what the body written there gives.
#[test]
fn what_is_around_a_call_reaches_into_the_body() {
    for condition in CONDITIONS {
        for body in BODIES {
            let defop = defined(body);
            for around in [
                |c: &str, e: &str| format!("(if {c} {e} 5)"),
                |c: &str, e: &str| format!("(if {c} 5 {e})"),
                |c: &str, e: &str| format!("(reset-when {c} {e})"),
                |c: &str, e: &str| format!("(every-when {c} {e})"),
            ] {
                let written = bits(&around(condition, body)).expect("values");
                let called = format!("{defop}{}", around(condition, "(f)"));
                assert_eq!(bits(&called), Some(written), "{called}");
            }
        }
    }
}

/// DEFOP-02, DEFOP-03: the parameters have the values of the arguments, in their order.
#[test]
fn a_parameter_has_the_value_of_its_argument() {
    const ARGUMENTS: &[&str] = &["7", "(+ 1 2)", "(let [n (+ (prev n 0) 1)] n)", "(prev 4 0)"];
    for first in ARGUMENTS {
        for second in ARGUMENTS {
            let written = bits(&format!("(let [x {first} y {second}] (- (* x 10) y))"));
            let called =
                format!("(defop f [(x Int) (y Int)] -> Int (- (* x 10) y)) (f {first} {second})");
            assert!(written.is_some());
            assert_eq!(bits(&called), written, "{called}");
        }
    }
}

/// TICK-05, DEFOP-12: a call on the top level whose head begins with a capital letter is a
/// declaration, also where a `defop` has that name, so nothing hangs on what stands in it.
#[test]
fn a_declaration_is_no_call_of_a_defop() {
    let with = |arguments: &str| {
        let program = format!("(defop Foo [(x Int)] -> Int x)\n(Foo {arguments})");
        run(&Program::new(&program), &Recording::ticks(TICKS))
    };
    for arguments in ["", "1.5", "true", "1 2"] {
        assert_eq!(with(arguments), with("1"), "{arguments}");
    }
}

/// DEFOP-34, DEFOP-36: an argument too many has no parameter; the engine still answers, also where
/// it is a `fn` whose calls the hints follow.
#[test]
fn an_argument_without_a_parameter_ends_in_an_answer() {
    for around in [
        "(d (fn [] 1))",
        "(every-when true (reset-when 2 (d (fn [] 1))))",
    ] {
        for params in ["[]", "[(g Int)]", "[(_ Int)]"] {
            for arguments in ["", "1 ", "1 2 "] {
                let call = around.replace("(d ", &format!("(d {arguments}"));
                let program = format!("(defop d {params} -> Int 1)\n{call}");
                let outcome = run(&Program::new(&program), &Recording::ticks(TICKS));
                assert!(!matches!(outcome, Outcome::Values { .. }), "{program}");
            }
        }
    }
}
