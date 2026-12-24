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

/// Where a condition over `e` stands, `<is>`: in the program itself, in an operator that it calls, and in a
/// `for-each`.
const PLACES: &[&str] = &[
    "<is>",
    "(ask e)",
    "(= 1 (sum (for-each [x [e]] (if <is> 1 0))))",
];

/// A program with a condition at one of the [`PLACES`], which counts in the branches of an `if` over it, and a
/// swap to the same with another condition. `<counted>` and `(own e)` are values with a counter in them.
fn over_a_swap(place: &str, condition: &str, line: &str, other: &str) -> Outcome {
    let program = |is: &str| {
        let counted = "(let [c (+ (prev c 0) 1)] (if (= (mod c 2) 0) (A) (C c c)))";
        let text = format!(
            "{TYPES}(defop fresh [] -> Bool (entered?))
             (defop own [(e E)] -> E (let [c (+ (prev c 0) 1)] (if (= (mod c 2) 0) e (C c c))))
             (defop ask [(e E)] -> Bool (let [n (+ (prev n 0) 1)] (and <is> (> n 0))))
             (let [k (let [n (+ (prev n 0) 1)] n) e (if (= (mod k 3) 0) (A) (C k k))]
               [(if {place} (let [a (+ (prev a 0) 1)] a) (let [b (+ (prev b 5) 1)] b)) k])"
        );
        text.replace("<is>", is).replace("<counted>", counted)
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
    for place in PLACES {
        for of in ["e", "<counted>", "(own e)", "(prev e (B))"] {
            let is = |case: &str| format!("(is {of} {case})");
            let written = |case: &str| format!("(match {of} (({case}) true) (_ false))");
            let over = |old: &str, new: &str| over_a_swap(place, old, ";; === swap 4 confirm", new);
            let first = over(&is("A"), &is("C"));
            assert!(
                matches!(first, Outcome::Values { .. }),
                "{place} {of}: {first:?}"
            );
            assert_eq!(first, over(&written("A"), &written("C _ _")));
        }
    }
}

/// LIB-56, REWRITE-02, SWAP-12: whether an `is` loses the bit of a branch as its `match` does, no rule says. The
/// engine stops where that decides whether a swap holds: where state stands in the `is`.
#[test]
fn a_swap_with_another_case_may_be_open() {
    let line = ";; === swap 4";
    for place in PLACES {
        for (of, is_open) in [
            ("e", false),
            ("(prev e (B))", false),
            ("<counted>", true),
            ("(own e)", true),
        ] {
            let is = |case: &str| format!("(is {of} {case})");
            let swapped = over_a_swap(place, &is("A"), line, &is("C"));
            assert_eq!(
                matches!(swapped, Outcome::Stop { .. }),
                is_open,
                "{place} {of}: {swapped:?}"
            );
            // The same case needs no word that confirms it.
            let stays = over_a_swap(place, &is("A"), line, &is("A"));
            let confirmed = over_a_swap(place, &is("A"), &format!("{line} confirm"), &is("A"));
            assert!(
                matches!(stays, Outcome::Values { .. }),
                "{place} {of}: {stays:?}"
            );
            assert_eq!(stays, confirmed, "{place} {of}");
        }
    }
}

/// LIB-56, REWRITE-02, ENTER-15: whether a branch of a `match` that was one of an `is` has the bit of that, no
/// rule says. The engine stops where an `(entered?)` asks for it, also with the word that confirms the swap. In an
/// operator and in a `for-each` it also stops where a later version could ask.
#[test]
fn an_is_that_becomes_a_match_may_be_open() {
    for place in PLACES {
        for line in [";; === swap 4", ";; === swap 4 confirm"] {
            for (written, asks) in [
                ("((A) (entered?)) (_ false)", true),
                ("((A) true) (_ (entered?))", true),
                ("((A) (fresh)) (_ false)", true),
                ("((A) true) (_ false)", false),
                ("((A) (< 1 2)) (_ (< 2 1))", false),
            ] {
                let written = format!("(match e {written})");
                let given = over_a_swap(place, "(is e A)", line, &written);
                assert_eq!(
                    matches!(given, Outcome::Stop { .. }),
                    asks || *place != "<is>",
                    "{place} {written}: {given:?}"
                );
            }
            // Without the word, whether the bits of the `match` are lost is open.
            for written in ["((C _ _) true) (_ false)", "((C _ _) (< 1 2)) (_ (< 2 1))"] {
                let written = format!("(match e {written})");
                let back = over_a_swap(place, &written, line, "(is e C)");
                assert_eq!(
                    matches!(back, Outcome::Stop { .. }),
                    !line.ends_with("confirm"),
                    "{place} {written}: {back:?}"
                );
            }
        }
    }
}

/// Conditions over `e`, each with what it stands for. `<A>` is the pattern of the case `A`.
const CONDITIONS_OVER_E: &[(&str, &str)] = &[
    ("(is e A)", "(match e (<A> true) (_ false))"),
    ("(is e B)", "(match e ((B) true) (_ false))"),
    (
        "(match e (<A> true) (_ false))",
        "(match e (<A> true) (_ false))",
    ),
    (
        "(match e (<A> false) (_ true))",
        "(match e (<A> false) (_ true))",
    ),
    (
        "(match e (<A> (entered?)) (_ false))",
        "(match e (<A> (entered?)) (_ false))",
    ),
    (
        "(match e (<A> (< 1 2)) (_ (< 2 1)))",
        "(match e (<A> (< 1 2)) (_ (< 2 1)))",
    ),
];

/// Uses of such a condition in which a swap decides by the text what goes where or runs again, in which it does
/// not run in every tick, and an island that ticks more slowly.
const USED_OVER_SWAPS: &[&str] = &[
    "(let <over> (every-when (= k 1) (if <is> k 0)))",
    "(let <over> (- (f <is> 10) (f <other> 100)))",
    "(let <over> (if (= (mod k 3) 1) (if <is> 1 2) 3))",
    "(let <over> (every-when (= (mod k 3) 1) (f <is> 10)))",
    "(defisland a :tick 20 :out [(o Int :init 0)] (let <over> (send (if <is> 1 2) -> o)))\n(port a o)",
];

/// LIB-56, REWRITE-02: over swaps that are confirmed an `is` gives what the `match` gives that it stands for, or
/// the engine stops. The case can have another payload after a swap, and then the text of the `match` has
/// changed (EVERY-16, SWAP-05).
#[test]
fn over_swaps_an_is_is_a_match_or_the_engine_stops() {
    let version = |used: &str, [is, other]: [&str; 2], has_a_part: bool| {
        let [case, pattern, value] = match has_a_part {
            true => ["(A Int)", "(A _)", "(A 1)"],
            false => ["(A)"; 3],
        };
        let over = format!("[k (let [n (+ (prev n 0) 1)] n) e (if (= (mod k 3) 0) (B) {value})]");
        let main = used.replace("<over>", &over).replace("<is>", is);
        let main = main.replace("<other>", other).replace("<A>", pattern);
        format!(
            "(defenum E {case} (B))
             (defop f [(b Bool) (n Int)] -> Int (let [c (+ (prev c 0) (if b n 1))] c))\n{main}"
        )
    };
    let of = |(short, long): (&'static str, &'static str)| [short, long];
    let (mut same, mut open) = (0, 0);
    for used in USED_OVER_SWAPS {
        for first in CONDITIONS_OVER_E {
            for second in CONDITIONS_OVER_E {
                for (parts, last) in [
                    ([false, false], 0),
                    ([false, false], 4),
                    ([false, true], 0),
                    ([true, true], 4),
                ] {
                    let last = CONDITIONS_OVER_E[last];
                    let [short, long] = [0, 1].map(|way| {
                        let [one, two, three] = [*first, *second, last].map(|it| of(it)[way]);
                        let other = of(CONDITIONS_OVER_E[1])[way];
                        // Two conditions change places with the first swap.
                        let second = match used.contains("<other>") {
                            true => [other, two],
                            false => [two, other],
                        };
                        let one = version(used, [one, other], parts[0]);
                        let two = version(used, second, parts[1]);
                        let three = version(used, [three, other], parts[1]);
                        format!(
                            "{one}\n;; === swap 1 confirm\n{two}\n;; === swap 3 confirm\n{three}"
                        )
                    });
                    match answer(&short) {
                        Outcome::Stop { .. } => open += 1,
                        is => {
                            assert!(matches!(is, Outcome::Values { .. }), "{short}: {is:?}");
                            assert_eq!(is, answer(&long), "{short}");
                            same += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(same > 0 && open > 0, "{same} {open}");
}

/// LIB-56, REWRITE-02, SWAP-19: whether an `is` is told from another one as its `match` is from another `match`,
/// no rule says. The engine stops where that decides which of two counters goes where, also with the word that
/// confirms the swap.
#[test]
fn which_of_two_is_stays_may_be_open() {
    let both = |around: &str, of: [&str; 2]| {
        let [one, other] = of.map(|case| format!("(is <counted> {case})"));
        around.replace("<one>", &one).replace("<other>", &other)
    };
    // In one branch, and in two, where each stays in its own and only loses the bits of its case.
    for (around, new, is_open) in [
        ("(= <one> <other>)", ["B", "A"], [false, false]),
        ("(= <one> <other>)", ["A", "A"], [true, true]),
        ("(if (= e (A)) <one> <other>)", ["B", "A"], [false, false]),
        ("(if (= e (A)) <one> <other>)", ["A", "B"], [true, false]),
    ] {
        let [old, new] = [["B", "A"], new].map(|of| both(around, of));
        for (word, is_open) in ["", " confirm"].into_iter().zip(is_open) {
            let given = over_a_swap("<is>", &old, &format!(";; === swap 4{word}"), &new);
            assert_eq!(
                matches!(given, Outcome::Stop { .. }),
                is_open,
                "{new}{word}: {given:?}"
            );
        }
    }
}

/// LIB-56, SWAP-05, SWAP-19: only the `match` that an `is` stands for has its text. One that binds a name has
/// another text to every reading, and so two counters go in their order.
#[test]
fn a_match_that_binds_a_name_is_no_is() {
    let both = |of: [&str; 2]| {
        let [one, other] =
            of.map(|condition| format!("(let [c (+ (prev c 0) (if {condition} 1 2))] c)"));
        format!("(= {one} {other})")
    };
    let old = both(["(is e C)", "(is e A)"]);
    for (written, is_open) in [
        ("(match e ((C _ _) true) (_ false))", true),
        ("(match e ((C x _) true) (_ false))", false),
        ("(match e ((C _ _) true) (x false))", false),
        ("(match e ((C _ _) 1.0) (_ 2.0))", false),
        // To a swap this one is beside the `match` that differs only in its literals.
        ("(match e ((C _ _) false) (_ true))", true),
    ] {
        let written = match written.contains("1.0") {
            true => format!("(< {written} 1.5)"),
            false => written.to_string(),
        };
        let new = both(["(is e B)", &written]);
        let given = over_a_swap("<is>", &old, ";; === swap 4 confirm", &new);
        assert_eq!(
            matches!(given, Outcome::Stop { .. }),
            is_open,
            "{new}: {given:?}"
        );
    }
}

/// LIB-56, EVERY-16, SWAP-05: with a module more before the one that has the type, the engine still stops where an
/// `is` becomes its `match` in an `every-when`, and still answers where the text of that stays.
#[test]
fn an_is_over_a_type_of_a_module_is_a_match() {
    let version = |condition: &str, other: [&str; 2]| {
        format!(
            "(module main)\n{}(use a :as a)
             (let [t (+ (prev t 0) 1) e (if (< t 100) (a/Go) (a/Pause))]
               [t (every-when (= t 1) (if {condition} t 0))])
             {}\n;; ---\n(module a)\n(defenum Move (Go) (Pause))",
            other[0], other[1]
        )
    };
    let alone = ["", ""];
    let beside = [
        "(use b :as b)\n",
        ";; ---\n(module b)\n(defenum Other (One))",
    ];
    let [is, written] = ["(is e a/Go)", "(match e ((a/Go) true) (_ false))"];
    for (old, new, other, is_open) in [
        (is, is, alone, false),
        (is, written, alone, true),
        (written, is, alone, true),
        (is, written, beside, true),
        (written, is, beside, true),
    ] {
        let [old, new] = [version(old, alone), version(new, other)];
        let given = answer(&format!("{old}\n;; === swap 3 confirm\n{new}"));
        assert_eq!(
            matches!(given, Outcome::Stop { .. }),
            is_open,
            "{new}: {given:?}"
        );
    }
}

/// LIB-56, ENTER-15: what is open in an island is open for the version, also where the text of `main` stays.
#[test]
fn an_is_in_an_island_beside_main_may_be_open() {
    let version = |condition: &str| {
        format!(
            "(defenum E (A) (B))
             (defisland a :tick 60 :out [(o Int :init 0)]
               (let [k (+ (prev k 0) 1) e (if (= (mod k 3) 0) (B) (A))]
                 (send (if {condition} k 0) -> o)))
             (defisland b :tick 60 :out [(o Int :init 0)] (let [k (+ (prev k 0) 1)] (send k -> o)))
             (+ (port a o) (port b o))"
        )
    };
    for (new, is_open) in [
        ("(is e A)", false),
        ("(is e B)", false),
        ("(match e ((A) (entered?)) (_ false))", true),
    ] {
        let [old, new] = ["(is e A)", new].map(version);
        let given = answer(&format!("{old}\n;; === swap 4 confirm\n{new}"));
        assert_eq!(
            matches!(given, Outcome::Stop { .. }),
            is_open,
            "{new}: {given:?}"
        );
    }
}

/// LIB-56, EVERY-16, SWAP-05: beside an `is`, each other `match` keeps the text that it has.
#[test]
fn a_match_beside_an_is_keeps_its_text() {
    let version = |condition: &str, number: &str| {
        format!(
            "(defenum E (A) (B))
             (let [k (let [n (+ (prev n 0) 1)] n) e (if (= (mod k 3) 0) (B) (A))]
               [(if (is e B) 1 0) (match e ((B) 1) (_ {number})) (every-when (= k 1) (if {condition} k 0))])"
        )
    };
    let old = version("(match e ((A) true) (_ false))", "2");
    for (condition, number) in [
        ("(match e ((A) true) (_ false))", "2"),
        ("(match e ((A) true) (_ false))", "3"),
        ("(match e ((A) false) (_ true))", "2"),
    ] {
        let new = version(condition, number);
        let given = answer(&format!("{old}\n;; === swap 4 confirm\n{new}"));
        assert!(matches!(given, Outcome::Values { .. }), "{new}: {given:?}");
    }
}

/// SWAP-12: an `is` that no tick has computed yet has nothing to lose. A swap at tick 2 brings an island that
/// first ticks later, and one at tick 3 changes the case that its `is` asks for.
#[test]
fn an_island_before_its_first_tick_loses_nothing() {
    let island = |case: &str| {
        format!(
            "{TYPES}(defisland a :tick 7 :out [(b Bool :init false)]
               (send (is (let [c (+ (prev c 0) 1)] (if (= (mod c 2) 0) (A) (B))) {case}) -> b))
             (if (port a b) 1 0)"
        )
    };
    let [old, new] = ["A", "B"].map(island);
    let given = answer(&format!("0\n;; === swap 2\n{old}\n;; === swap 3\n{new}"));
    assert!(matches!(given, Outcome::Values { .. }), "{given:?}");
    let at_once = answer(&format!("0\n;; === swap 2\n{new}"));
    let (Outcome::Values { ticks, .. }, Outcome::Values { ticks: others, .. }) = (given, at_once)
    else {
        panic!("a swap to the island alone");
    };
    assert_eq!(ticks, others);
}

/// LIB-56, MATCH-04: a case that no type of the program has stops the engine where it stops at its `match`.
#[test]
fn a_case_that_nobody_knows_is_none_of_a_match() {
    let given = |is: &str| answer(&format!("{TYPES}(let [o (A)] {is})"));
    let first = given("(is o Nope)");
    assert!(matches!(first, Outcome::Stop { .. }), "{first:?}");
    assert_eq!(first, given("(match o ((Nope) true) (_ false))"));
}

/// LIB-56, FIND-07: that a type has no such case is a mistake in the line of the `is`, also where that is a step
/// of a chain, which begins in another line.
#[test]
fn a_case_of_another_type_is_a_mistake_of_the_is() {
    for (chain, is) in [
        ("(|> 1\n (is Some))", "(let [o 1]\n (is o Some))"),
        ("(|> 1\n (+ 2)\n (is A))", "(let [o\n (+ 1 2)]\n (is o A))"),
        (
            "(|> (A)\n (is A)\n (is A))",
            "(let [o\n (is (A) A)]\n (is o A))",
        ),
    ] {
        let first = answer(&format!("{TYPES}{chain}"));
        assert!(matches!(first, Outcome::Error { .. }), "{chain}: {first:?}");
        assert_eq!(first, answer(&format!("{TYPES}{is}")), "{chain}");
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
