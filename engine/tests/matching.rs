//! Relations between the answers to programs with `match` (AGENTS.md rule 30). What such a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

const TYPES: &str = "(defenum E (A) (B) (C Int (n Int)))
(defenum F (D E) (G))
(defenum H (X) (Y))
(defrecord P (a Int) (e E))
";

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// The value of each tick; `None` where there are no values.
fn values(text: &str) -> Option<Vec<Option<Value>>> {
    match answer(text) {
        Outcome::Values { ticks, .. } => Some(ticks.into_iter().map(|tick| tick.value).collect()),
        _ => None,
    }
}

/// Whether two programs over these types give the same values, and whether they give any.
fn alike(one: &str, other: &str) {
    let values = |main: &str| values(&format!("{TYPES}{main}"));
    let first = values(one);
    assert!(first.is_some(), "{one}");
    assert_eq!(first, values(other), "{one}\n{other}");
}

/// Expressions of the type `Int`, with and without state.
const INTS: &[&str] = &[
    "7",
    "(+ 1 2)",
    "(let [n (+ (prev n 0) 1)] n)",
    "(prev 3 5)",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
];

/// Conditions, some of which change from tick to tick.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(let [g (not (prev g false))] g)",
    "(let [n (+ (prev n 0) 1)] (= (mod n 3) 0))",
];

/// MATCH-02: a name as the whole pattern binds the value, as `let` does.
#[test]
fn a_name_is_a_let() {
    for value in INTS {
        for body in ["x", "(+ x (prev x 0))", "(let [n (+ (prev n 0) x)] n)"] {
            alike(
                &format!("(match {value} (x {body}))"),
                &format!("(let [x {value}] {body})"),
            );
        }
    }
}

/// MATCH-01, MATCH-03, IF-02, PREV-03: a `match` over two cases runs one branch, as an `if` does,
/// and in the other a cell keeps what it holds.
#[test]
fn two_cases_are_an_if() {
    for condition in CONDITIONS {
        for one in INTS {
            for other in INTS {
                let of = format!("(match (if {condition} (X) (Y))");
                let same = format!("(if {condition} {one} {other})");
                alike(&format!("{of} ((X) {one}) ((Y) {other}))"), &same);
                alike(&format!("{of} ((Y) {other}) ((X) {one}))"), &same);
                alike(&format!("{of} ((X) {one}) (_ {other}))"), &same);
                alike(&format!("{of} ((Y) {other}) (_ {one}))"), &same);
            }
        }
    }
}

/// MATCH-03: a branch behind one that takes every value changes nothing.
#[test]
fn the_first_branch_that_fits_holds() {
    for value in ["(A)", "(C 1 2)", "(if (= (every 2 1) 1) (A) (B))"] {
        for all in ["_", "x"] {
            alike(
                &format!("(match {value} ((B) 1) ({all} 2) ((A) 3) ((C _ _) 4))"),
                &format!("(match {value} ((B) 1) ({all} 2))"),
            );
        }
    }
}

/// MATCH-02, ENUM-05: the names of a pattern have the values that the case was built of, in their
/// order, also in a pattern in a pattern.
#[test]
fn a_pattern_gives_back_the_payload() {
    for first in INTS {
        for second in INTS {
            let same = format!("(let [x {first} y {second}] (- (* x 10) y))");
            let case = format!("(C {first} {second})");
            alike(
                &format!("(match {case} ((C x y) (- (* x 10) y)) (_ 0))"),
                &same,
            );
            alike(
                &format!("(match (D {case}) ((D (C x y)) (- (* x 10) y)) (_ 0))"),
                &same,
            );
            let record = format!("(P :a {first} :e (C 1 {second}))");
            alike(
                &format!("(let [p {record}] (match p.e ((C _ y) (- (* p.a 10) y)) (_ 0)))"),
                &same,
            );
        }
    }
}

/// MATCH-01: `_` takes every value and names none.
#[test]
fn a_pattern_without_names_is_its_branch() {
    for value in ["(A)", "(C 1 2)"] {
        for body in INTS {
            alike(&format!("(match {value} (_ {body}))"), body);
        }
    }
}

/// MATCH-02, LET-08: a branch is no call, so what the program or the library names otherwise with the word
/// that stands first in it changes nothing.
#[test]
fn a_branch_is_no_call_of_what_its_name_means() {
    const DEFINED: &str = "(Stored u :type Int :else 0)
(Control c :default 1)
(definterface I [t] (m [(x t)] -> t))
(defop often [(x Int)] -> Int (sum [x x]))
";
    let programs = [
        "(match 3 (NAME (+ NAME 1)))",
        "(match 3 (NAME 7))",
        "(count (for-each [a [1 2] :key a] (match a (NAME (+ NAME 1)))))",
        "(instance I Int (m [x] (match x (NAME (+ NAME x)))))\n(m 2)",
        "(instance I Int (m [x] (match x (NAME (+ NAME true)))))\n(m 2)",
    ];
    for name in [
        "count", "sum", "often", "m", "stored", "control", "entered?", "now", "generate",
    ] {
        for program in programs {
            let with = |name: &str| answer(&format!("{DEFINED}{}", program.replace("NAME", name)));
            let any = with("y");
            assert!(!matches!(any, Outcome::Stop { .. }), "{program}");
            assert_eq!(with(name), any, "{name}: {program}");
        }
    }
}

/// ADR-0053 sentence 5: a `match` in a `match`, in its value and in its branches, and patterns in
/// one another, however deep, end in an answer.
#[test]
fn no_depth_aborts_the_engine() {
    for depth in [10, 100, 20_000] {
        let mut types = String::from("(defenum E0 (K0 Int))\n");
        for n in 1..depth {
            types += &format!("(defenum E{n} (K{n} E{}))\n", n - 1);
        }
        let heads: String = (0..depth).rev().map(|n| format!("(K{n} ")).collect();
        let ends = ")".repeat(depth);
        for main in [
            format!("(match {heads}1{ends} ({heads}x{ends} x))"),
            format!("(match {heads}1{ends} ({heads}x))"),
            "(match ".repeat(depth) + "1" + &" (x x))".repeat(depth),
            "(match 1 (x ".repeat(depth) + "x" + &"))".repeat(depth),
            "(match (K0 1) ((K0 x) ".repeat(depth) + "x" + &"))".repeat(depth),
        ] {
            // The outcome counts only as one: the engine did not abort.
            answer(&format!("{types}{main}"));
        }
    }
}
