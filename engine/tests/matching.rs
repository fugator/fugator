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

/// SWAP-57: what an `is` asks for can change with every swap, also where state stands in its value, for it remembers
/// no branch that could be lost (SWAP-12).
#[test]
fn a_swap_with_another_case_needs_no_word() {
    for place in PLACES {
        for of in ["e", "<counted>", "(own e)", "(prev e (B))"] {
            let is = |case: &str| format!("(is {of} {case})");
            for case in ["A", "C"] {
                let [bare, confirmed] = [";; === swap 4", ";; === swap 4 confirm"]
                    .map(|line| over_a_swap(place, &is("A"), line, &is(case)));
                assert!(
                    matches!(bare, Outcome::Values { .. }),
                    "{place} {of}: {bare:?}"
                );
                assert_eq!(bare, confirmed, "{place} {of} {case}");
            }
        }
    }
}

/// SWAP-57: to a swap an `is` is a call like `=`, which gives the same here, and not the `match` that it stands for:
/// what comes in its place or was there before it begins and ends alike.
#[test]
fn an_is_leaves_a_swap_what_an_equality_leaves_it() {
    let [is, equality] = ["(is e A)", "(= e (A))"];
    for place in PLACES {
        for line in [";; === swap 4", ";; === swap 4 confirm"] {
            for written in [
                "(match e ((A) (entered?)) (_ false))",
                "(match e ((A) true) (_ (entered?)))",
                "(match e ((A) (fresh)) (_ false))",
                "(match e ((A) true) (_ false))",
                "(match e ((A) (< 1 2)) (_ (< 2 1)))",
                "(match (own e) ((A) true) (_ false))",
            ] {
                let gone = [is, equality].map(|of| over_a_swap(place, of, line, written));
                assert!(
                    matches!(gone[0], Outcome::Values { .. }),
                    "{place} {written}: {gone:?}"
                );
                assert_eq!(gone[0], gone[1], "{place} {line} {written}");
                let come = [is, equality].map(|of| over_a_swap(place, written, line, of));
                assert!(
                    matches!(come[0], Outcome::Values { .. }),
                    "{place} {written}: {come:?}"
                );
                assert_eq!(come[0], come[1], "{place} {line} back from {written}");
            }
        }
    }
}

/// Conditions over `e`, each with one that gives the same and has as many parts to a swap. `<A>` is the pattern of the
/// case `A`, and `<a>` its value.
const CONDITIONS_OVER_E: &[(&str, &str)] = &[
    ("(is e A)", "(= e <a>)"),
    ("(is e B)", "(= e (B))"),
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

/// SWAP-57, EVERY-16, SWAP-19: over swaps that are confirmed an `is` gives what an equality gives in its place.
#[test]
fn over_swaps_an_is_is_a_call_like_an_equality() {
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
             (defop f [(b Bool) (n Int)] -> Int (let [c (+ (prev c 0) (if b n 1))] c))\n{}",
            main.replace("<a>", value)
        )
    };
    let of = |(short, long): (&'static str, &'static str)| [short, long];
    for used in USED_OVER_SWAPS {
        for first in CONDITIONS_OVER_E {
            for second in CONDITIONS_OVER_E {
                for (has_a_part, last) in [(false, 0), (false, 4), (true, 4)] {
                    let last = CONDITIONS_OVER_E[last];
                    let [is, equality] = [0, 1].map(|way| {
                        let [one, two, three] = [*first, *second, last].map(|it| of(it)[way]);
                        let other = of(CONDITIONS_OVER_E[1])[way];
                        // Two conditions change places with the first swap.
                        let second = match used.contains("<other>") {
                            true => [other, two],
                            false => [two, other],
                        };
                        let one = version(used, [one, other], has_a_part);
                        let two = version(used, second, has_a_part);
                        let three = version(used, [three, other], has_a_part);
                        format!(
                            "{one}\n;; === swap 1 confirm\n{two}\n;; === swap 3 confirm\n{three}"
                        )
                    });
                    let given = answer(&is);
                    assert!(matches!(given, Outcome::Values { .. }), "{is}: {given:?}");
                    assert_eq!(given, answer(&equality), "{is}");
                }
            }
        }
    }
}

/// SWAP-57, MOD-23: the same with a case of another module, beside which a swap brings one more.
#[test]
fn an_is_over_a_type_of_a_module_is_a_call_like_an_equality() {
    let version = |condition: &str, other: [&str; 2]| {
        format!(
            "(module main)\n{}(use a :as a)
             (let [t (+ (prev t 0) 1) e (if (< t 100) (a/Go) (a/Pause))]
               [t (every-when (= t 1) (if {condition} t 0))])
             ;; ---\n(module a)\n(defenum Move (Go) (Pause)){}",
            other[0], other[1]
        )
    };
    let alone = ["", ""];
    let beside = [
        "(use b :as b)\n",
        "\n;; ---\n(module b)\n(defenum Other (One))",
    ];
    let [is, equality] = ["(is e a/Go)", "(= e (a/Go))"];
    let written = "(match e ((a/Go) true) (_ false))";
    for other in [alone, beside] {
        let over = |old: &str, new: &str| {
            let [old, new] = [version(old, alone), version(new, other)];
            answer(&format!("{old}\n;; === swap 3 confirm\n{new}"))
        };
        let stays = over(is, is);
        assert!(matches!(stays, Outcome::Values { .. }), "{stays:?}");
        assert_eq!(stays, over(equality, equality));
        assert_eq!(over(is, written), over(equality, written));
        assert_eq!(over(written, is), over(written, equality));
    }
}

/// SWAP-66, SWAP-12, SWAP-13: a `became?` is another operator to a swap than the `rising` it stands for, as `falling`
/// is: without the word that confirms it the swap is refused, and with it the new one begins anew.
#[test]
fn a_became_and_its_rising_have_nothing_of_each_other() {
    let version = |edge: &str| {
        format!(
            "{TYPES}(let [k (let [n (+ (prev n 0) 1)] n) e (if (= (mod k 3) 0) (A) (B))] (if {edge} k 0))"
        )
    };
    let over = |old: &str, word: &str, new: &str| {
        let [old, new] = [old, new].map(version);
        answer(&format!("{old}\n;; === swap 4{word}\n{new}"))
    };
    let [became, rising] = ["(became? e A)", "(rising (is e A))"];
    for [old, new] in [[became, rising], [rising, became]] {
        let refused = over(old, "", new);
        assert!(matches!(refused, Outcome::Values { .. }), "{refused:?}");
        assert_eq!(refused, answer(&version(old)), "{old}");
        // Beside no edge there is nothing to lose, and what comes begins anew all the same.
        assert_eq!(
            over(old, " confirm", new),
            over("(is e A)", "", new),
            "{old}"
        );
    }
    // One that asks for another case goes on with what it remembers.
    assert_eq!(
        over(became, "", "(became? e B)"),
        over(became, " confirm", "(became? e B)")
    );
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
    ] {
        let first = answer(&format!("{TYPES}{form}"));
        assert!(matches!(first, Outcome::Error { .. }), "{form}: {first:?}");
        assert_eq!(first, answer(&format!("{TYPES}(is (B) (B))")), "{form}");
    }
    // By its bare name it is no step, and like any form it does not stand alone (LIB-64).
    let [first, other] = ["is", "match"].map(|name| answer(&format!("{TYPES}(|> (A) {name})")));
    assert!(matches!(first, Outcome::Error { .. }), "{first:?}");
    assert_eq!(first, other);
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

/// MATCH-12: the name of a type is no case, whichever type it is, in a pattern as beside `is` and `became?`.
#[test]
fn the_name_of_a_type_is_no_case() {
    let findings = |main: &str| match answer(&format!(
        "{TYPES}(definterface I [t] (i [(x t)] -> Int))\n{main}"
    )) {
        Outcome::Error { findings } => findings,
        other => panic!("{main}: {other:?}"),
    };
    let of_a_pattern = findings("(match (A) ((E) 1) (_ 2))");
    for name in ["E", "H", "P", "I"] {
        assert_eq!(
            findings(&format!("(match (A) (({name}) 1) (_ 2))")),
            of_a_pattern
        );
        assert_eq!(findings(&format!("(is (A) {name})")), of_a_pattern);
        assert_eq!(findings(&format!("(became? (A) {name})")), of_a_pattern);
    }
}
