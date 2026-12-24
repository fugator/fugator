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

/// Values whose case may be another from tick to tick, where `<c>` is a condition, and cases with the number of
/// parts in their payload, some of them of another type.
const OF_CASES: &[(&str, &[(&str, usize)])] = &[
    (
        "(if <c> (A) (C 1 2))",
        &[("A", 0), ("B", 0), ("C", 2), ("G", 0)],
    ),
    ("(D (if <c> (A) (B)))", &[("D", 1), ("G", 0), ("Some", 1)]),
    ("(C 1 (if <c> 2 3))", &[("A", 0), ("C", 2)]),
    (
        "(if <c> (Some (X)) (None))",
        &[("Some", 1), ("None", 0), ("X", 0)],
    ),
    (
        "(let [q (if <c> (Y) (prev q (X)))] q)",
        &[("X", 0), ("Y", 0), ("None", 0)],
    ),
];

/// Uses of `<is>`, a condition over `o`, which is `<o>`.
const OF_IS: &[&str] = &[
    "(let [o <o>] <is>)",
    "(let [o <o>] (if <is> (let [n (+ (prev n 0) 1)] n) (let [m (+ (prev m 5) 2)] m)))",
    "(let [o <o>] (reset-when <is> (let [n (+ (prev n 0) 1)] n)))",
    "(let [o <o> f (fn [o] <is>)] [(f o) (f (prev o <o>))])",
    "(for-each [x [0 1 2] :key x] (if (= x 1) true (let [o <o>] <is>)))",
    "(let [o <o>] (generate (rel 1.0) (fn [p] (if <is> p.px.x 9))))",
    "(generate (rel 1.0) (fn [p] (let [o <o>] (if <is> p.px.x 9))))",
    "(let [r (generate (rel 1.0) (fn [p] <o>))]
       (generate (rel 1.0) (fn [p] (let [o (texel r p.px)] <is>))))",
    "(let [o (generate (rel 1.0) (fn [p] <o>))] <is>)",
    "(let [o [<o>]] <is>)",
];

/// LIB-56, MATCH-04, GPU-30: `is` is the `match` that it stands for, wherever it stands, also where the program
/// has a mistake.
#[test]
fn is_is_a_match() {
    let (mut with_values, mut with_a_mistake) = (0, 0);
    for used in OF_IS {
        for (value, cases) in OF_CASES {
            for condition in CONDITIONS {
                for (case, parts) in *cases {
                    let with = |is: &str| {
                        let text = used.replace("<is>", is).replace("<o>", value);
                        format!("{TYPES}{}", text.replace("<c>", condition))
                    };
                    let short = with(&format!("(is o {case})"));
                    let payload = " _".repeat(*parts);
                    let long = with(&format!("(match o (({case}{payload}) true) (_ false))"));
                    let is = answer(&short);
                    match is {
                        Outcome::Values { .. } => with_values += 1,
                        Outcome::Error { .. } => with_a_mistake += 1,
                        _ => {}
                    }
                    assert_eq!(is, answer(&long), "{short}\n{long}");
                }
            }
        }
    }
    assert!(with_values > 0 && with_a_mistake > 0);
}

/// A program with this condition over `e` or over a value with a counter in it, which counts in its branches.
fn over_a_swap(condition: &str, line: &str, other: &str) -> Outcome {
    let program = |is: &str| {
        let counted = "(let [c (+ (prev c 0) 1)] (if (= (mod c 2) 0) (A) (C c c)))";
        format!(
            "{TYPES}(let [k (let [n (+ (prev n 0) 1)] n) e (if (= (mod k 3) 0) (A) (C k k))]
               [(if {} (let [a (+ (prev a 0) 1)] a) (let [b (+ (prev b 5) 1)] b)) k])",
            is.replace("<counted>", counted)
        )
    };
    answer(&format!(
        "{}\n{line}\n{}",
        program(condition),
        program(other)
    ))
}

/// LIB-56, SWAP-14: over a swap that is confirmed and asks for another case, the state is what it is over that
/// of the `match`.
#[test]
fn is_is_a_match_over_a_swap() {
    for of in ["e", "<counted>", "(prev e (B))"] {
        let is = |case: &str| format!("(is {of} {case})");
        let written = |case: &str| format!("(match {of} (({case}) true) (_ false))");
        let line = ";; === swap 4 confirm";
        let first = over_a_swap(&is("A"), line, &is("C"));
        assert!(matches!(first, Outcome::Values { .. }), "{of}: {first:?}");
        assert_eq!(first, over_a_swap(&written("A"), line, &written("C _ _")));
    }
}

/// LIB-56, REWRITE-02, SWAP-12: whether an `is` loses the bit of a branch as its `match` does, no rule says. The
/// engine stops where that decides whether a swap holds: where state stands in the `is`.
#[test]
fn a_swap_with_another_case_may_be_open() {
    let line = ";; === swap 4";
    for (of, is_open) in [("e", false), ("(prev e (B))", false), ("<counted>", true)] {
        let is = |case: &str| format!("(is {of} {case})");
        let swapped = over_a_swap(&is("A"), line, &is("C"));
        assert_eq!(matches!(swapped, Outcome::Stop { .. }), is_open, "{of}");
        // The same case needs no word that confirms it.
        let stays = over_a_swap(&is("A"), line, &is("A"));
        let confirmed = over_a_swap(&is("A"), &format!("{line} confirm"), &is("A"));
        assert!(matches!(stays, Outcome::Values { .. }), "{of}: {stays:?}");
        assert_eq!(stays, confirmed, "{of}");
    }
}

/// LIB-57: with more or fewer parts, or with something else than a name as the case, it is a mistake whatever
/// the value is.
#[test]
fn an_is_has_a_value_and_a_name() {
    for form in [
        "(is)",
        "(is (A))",
        "(is A)",
        "(is (A) (A))",
        "(is (A) 1)",
        "(is (A) A B)",
        "(is (A) A 1)",
        "(|> (A) is)",
    ] {
        let first = answer(&format!("{TYPES}{form}"));
        assert!(matches!(first, Outcome::Error { .. }), "{form}: {first:?}");
        assert_eq!(first, answer(&format!("{TYPES}(is (B) (B))")), "{form}");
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
