//! Relations between a program with `hold-when` or `prev … :reset` and the one that its rule says it stands for
//! (AGENTS.md rule 30). What a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// Conditions over the tick `t`; the last three are wrong.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(= t 4)",
    "(= (mod t 3) 0)",
    "(let [g (not (prev g false))] g)",
    "t",
    "(nobody t)",
    "(fn [x] x)",
];

/// Values that change, each with a start value of its type; in the last ones something is wrong.
const VALUES: &[(&str, &str)] = &[
    ("t", "0"),
    ("(* 0.5 (float t))", "9.0"),
    ("(let [n (+ (prev n 0) t)] n)", "(+ 3 4)"),
    ("(range (mod t 3))", "[7 8]"),
    ("(vec2 (float t) 1.0)", "(vec2 0.0 0.0)"),
    ("(if (entered?) t 5)", "(let [k 2] k)"),
    ("t", "0.5"),
    ("t", "nobody"),
    ("(+ true t)", "0"),
    ("(fn [x] x)", "(fn [x] x)"),
];

/// Where such a form stands: `HERE` is its place.
const PLACES: &[&str] = &[
    "(let [t (+ (prev t 0) 1)] HERE)",
    "(let [t (+ (prev t 0) 1) a HERE b HERE] [a b])",
    "(let [t (+ (prev t 0) 1)] (reset-when (= (mod t 5) 0) HERE))",
    "(let [t (+ (prev t 0) 1)] (every-when (= (mod t 2) 0) HERE))",
    "(let [t (+ (prev t 0) 1)] (if (< (mod t 4) 2) HERE HERE))",
    "(let [u (+ (prev u 0) 1)] (for-each [t [u 4 (mod u 3)]] HERE))",
    "(defop held [(t Int)] HERE) (let [n (+ (prev n 0) 1)] [(held n) (held 3)])",
    "(let [t (+ (prev t 0) 1) f (fn [x] HERE)] (f 1))",
    "(let [t 1] (generate (rel 1.0) (fn [p] (let [q HERE] 1.0))))",
];

/// Runs the check for each form, each with what it stands for, wherever it stands.
fn each_stands_for(form: impl Fn(&str, &str, &str) -> [String; 2]) {
    let mut computed = 0;
    for condition in CONDITIONS {
        for (value, start) in VALUES {
            let [short, long] = form(condition, value, start);
            for place in PLACES {
                let [short, long] = [&short, &long].map(|form| place.replace("HERE", form));
                let outcome = answer(&short);
                computed += usize::from(matches!(outcome, Outcome::Values { .. }));
                assert_eq!(outcome, answer(&long), "{short}");
            }
        }
    }
    assert!(computed > 0);
}

/// REWRITE-02, REWRITE-03: a `hold-when` gives and finds what the `let` with a name of its own does.
#[test]
fn a_hold_when_is_a_let() {
    each_stands_for(|condition, value, start| {
        [
            format!("(hold-when {condition} {value} :init {start})"),
            format!("(let [held (if {condition} {value} (prev held {start}))] held)"),
        ]
    });
}

/// REWRITE-02, PREV-15: a `prev` with a `:reset` gives and finds what the `if` does, also where its start value is
/// wrong, which then stands twice.
#[test]
fn a_prev_with_a_reset_is_an_if() {
    each_stands_for(|condition, value, start| {
        [
            format!("(let [v {value}] (prev v {start} :reset {condition}))"),
            format!("(let [v {value}] (if {condition} {start} (prev v {start})))"),
        ]
    });
    each_stands_for(|condition, value, start| {
        [
            format!("(prev {value} {start} :reset {condition})"),
            format!("(if {condition} {start} (prev {value} {start}))"),
        ]
    });
}

/// REWRITE-03: those that stand in each other hold each its own value.
#[test]
fn each_hold_when_has_its_own_cell() {
    let over = |of: [&str; 2], inner: &str| {
        let [before, behind] = of;
        format!("{before}{inner}{behind}")
    };
    let short = ["(hold-when (= (mod t 4) 1) (+ t ", ") :init 7)"];
    let long = |name: &str| {
        [
            format!("(let [{name} (if (= (mod t 4) 1) (+ t "),
            format!(") (prev {name} 7))] {name})"),
        ]
    };
    let [a, b, c] = ["a", "b", "c"].map(long);
    let [a, b, c] = [&a, &b, &c].map(|of| [of[0].as_str(), of[1].as_str()]);
    let around = |inner: &str| format!("(let [t (+ (prev t 0) 1)] {inner})");
    let held = around(&over(short, &over(short, &over(short, "1"))));
    assert_eq!(
        answer(&held),
        answer(&around(&over(a, &over(b, &over(c, "1")))))
    );
}

/// LET-11: a binding hides the name of a rewrite, and a call of it is a call of what is bound.
#[test]
fn a_binding_hides_a_rewrite() {
    let with = |name: &str| format!("(let [{name} (fn [a b c d] (+ a b d))] ({name} 1 2 :init 3))");
    let hidden = answer(&with("hold-when"));
    assert!(matches!(hidden, Outcome::Values { .. }), "{hidden:?}");
    assert_eq!(hidden, answer(&with("add")));
}

/// REWRITE-04: however else a `hold-when` is written, it is wrong in the same way, and what is wrong in it is found
/// all the same.
#[test]
fn a_hold_when_is_written_in_one_way() {
    let findings = |parts: &str| match answer(&format!("(hold-when {parts})")) {
        Outcome::Error { findings } => findings,
        other => panic!("{parts}: {other:?}"),
    };
    let first = findings("");
    for parts in [
        "true",
        "true 1",
        "true 1 0",
        "true 1 :init",
        "true 1 :start 0",
        "true :init 0 1",
        "true 1 :init 0 2",
    ] {
        assert_eq!(findings(parts), first, "{parts}");
        let inside = findings(&format!("{parts} 1\n(+ 1 true)"));
        assert!(first.iter().all(|of| inside.contains(of)), "{parts}");
        assert!(inside.iter().any(|of| !first.contains(of)), "{parts}");
    }
}

/// ADR-0053 sentence 5: a start value stands twice in what a `:reset` stands for, so each one in the start value of
/// another doubles it; the engine writes out what is not too much, and says so where it is.
#[test]
fn what_rewrites_write_has_a_limit() {
    let nested = |depth: usize| {
        let mut text = String::from("0");
        for _ in 0..depth {
            text = format!("(prev 1 {text} :reset false)");
        }
        answer(&text)
    };
    assert!(!matches!(nested(6), Outcome::Stop { .. }));
    for depth in [40, 2_000] {
        let outcome = nested(depth);
        assert!(matches!(outcome, Outcome::Stop { .. }), "{outcome:?}");
    }
}

/// REWRITE-03: a `hold-when` stands once in what it stands for, so those in each other double nothing.
#[test]
fn those_in_each_other_do_not_grow() {
    let mut text = String::from("t");
    for k in 0..40 {
        text = format!("(hold-when (< t {k}) {text} :init {k})");
    }
    let outcome = answer(&format!("(let [t (+ (prev t 0) 1)] {text})"));
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
}

/// RAND-10: a `random` or a `new-id` in a `hold-when` has the place it has in an `if` that stands there; what only
/// goes through a `hold-when` has its own place.
#[test]
fn a_hold_when_gives_a_place_the_name_of_its_branch_alone() {
    for around in ["HERE", "(let [a HERE] a)", "(+ (random 1) HERE)"] {
        for (held, chosen) in [
            (
                "(hold-when true (random 1) :init 0.0)",
                "(if true (random 1) 0.0)",
            ),
            (
                "(hold-when (< (random 1) 2.0) (random 1) :init 0.0)",
                "(if (< (random 1) 2.0) (random 1) 0.0)",
            ),
            (
                "(hold-when true (hold-when true (random 1) :init 0.0) :init 0.0)",
                "(if true (if true (random 1) 0.0) 0.0)",
            ),
            ("(hold-when true (f) :init 0.0)", "(if true (f) 0.0)"),
        ] {
            let [held, chosen] = [held, chosen].map(|of| {
                let of = around.replace("HERE", of);
                answer(&format!("(defop f [] -> Float (random 1))\n{of}"))
            });
            assert!(matches!(held, Outcome::Values { .. }), "{held:?}");
            assert_eq!(held, chosen, "{around}");
        }
    }
    let beside = answer("(let [x (random 1)] (= x (hold-when true x :init 0.0)))");
    assert_eq!(beside, answer("(let [x (random 1)] (= x x))"));
}

/// SWAP-53: a `hold-when` keeps its value when a swap puts another one around it or takes that one away. While the other
/// one is open, no swap is seen, and one that opens later shows the value that was held. Where a swap changes nothing
/// between them, each keeps its own (SWAP-08).
#[test]
fn a_hold_when_keeps_its_value_when_a_swap_puts_another_around_it() {
    let of = |body: &str| format!("(let [t (+ (prev t 0) 1)] {body})");
    let inner = "(hold-when (< t 3) t :init 0)";
    let open = format!("(hold-when (< t 99) {inner} :init 9)");
    let both = format!("(hold-when (= t {TICKS}) {inner} :init 9)");
    // Another two in each other stand beside it before and after.
    let beside = "(hold-when (= t 8) (hold-when (< t 4) t :init 0) :init 5)";
    let two = |first: &str| of(&format!("(if (= t 7) {beside} {first})"));
    let swap = |from: &str, to: &str| answer(&format!("{from}\n;; === swap 3 confirm\n{to}"));
    let ticks = |outcome: Outcome| match outcome {
        Outcome::Values { ticks, .. } => ticks,
        _ => panic!("{outcome:?}"),
    };
    for within in [&of as &dyn Fn(&str) -> String, &two] {
        let [inner, open, both] = [inner, &open, &both].map(within);
        let held = ticks(answer(&inner));
        assert_eq!(held, ticks(swap(&inner, &open)), "{open}");
        assert_eq!(held, ticks(swap(&open, &inner)), "{open}");
        assert_eq!(held.last(), ticks(swap(&inner, &both)).last(), "{both}");
    }
    let (inner, both) = (of(inner), of(&both));
    for version in [&inner, &both] {
        assert_eq!(swap(version, version), answer(version));
    }
}
