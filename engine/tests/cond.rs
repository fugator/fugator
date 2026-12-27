//! Relations between a `cond` and what its rules compare it with: the `if` in each other that it stands for, a `match`
//! whose branches lie side by side as its cases do, and itself in another version (AGENTS.md rule 30). What a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// Conditions over the tick `t`.
const CONDITIONS: [&str; 6] = [
    "true",
    "false",
    "(= t 4)",
    "(= (mod t 3) 0)",
    "(let [g (not (prev g false))] g)",
    "(every-when (= (mod t 4) 2) (< (mod t 7) 3))",
];

/// Conditions that ask whether the context around the `cond` was entered, some of them only when they run.
const ASKING_CONDITIONS: [&str; 6] = [
    "false",
    "(and (entered?) (< t 7))",
    "(every-when (= (mod t 4) 2) (entered?))",
    "(= (mod t 3) 0)",
    "(let [g (if (entered?) (= (mod t 2) 0) (not (prev g false)))] g)",
    "(every-when (< (mod t 5) 3) (if (entered?) (= t 6) (= (mod t 2) 1)))",
];

/// Values that hold state; `K` is another number in each case.
const VALUES: [&str; 4] = [
    "K",
    "(let [n (+ (prev n K) 1)] n)",
    "(+ t (every-when (= (mod t 3) K) t))",
    "(if (< (mod t 5) K) (prev t 0) (let [n (+ (prev n t) K)] n))",
];

/// Values that ask whether their case was entered.
const ASKING: [&str; 3] = [
    "(if (entered?) K t)",
    "(let [n (if (entered?) K (+ (prev n 0) 1))] n)",
    "(every-when (= (mod t 3) 1) (if (entered?) K t))",
];

/// Where a `cond` stands: `HERE` is its place.
const PLACES: [&str; 6] = [
    "(let [t (+ (prev t 0) 1)] HERE)",
    "(let [t (+ (prev t 0) 1) a HERE b HERE] [a b])",
    "(let [t (+ (prev t 0) 1)] (reset-when (= (mod t 5) 0) HERE))",
    "(let [t (+ (prev t 0) 1)] (if (< (mod t 4) 2) HERE HERE))",
    "(let [u (+ (prev u 0) 1)] (for-each [t [u 4 (mod u 3)]] HERE))",
    "(defop there [(t Int)] -> Int HERE) (let [n (+ (prev n 0) 1)] [(there n) (there 3)])",
];

/// Three cases with these conditions, and one behind them.
struct Cases<'c> {
    conditions: [&'c str; 3],
    values: [String; 4],
}

impl Cases<'_> {
    fn cond(&self) -> String {
        let ([a, b, c], [x, y, z, last]) = (&self.conditions, &self.values);
        format!("(cond ({a} {x}) ({b} {y}) ({c} {z}) :else {last})")
    }

    fn stairs(&self) -> String {
        let ([a, b, c], [x, y, z, last]) = (&self.conditions, &self.values);
        format!("(if {a} {x} (if {b} {y} (if {c} {z} {last})))")
    }
}

/// Cases with every two of the conditions beside another one, and these values in turn.
fn each_with(conditions: [&str; 6], values: &[&str], mut check: impl FnMut(Cases<'_>)) {
    let value = |k: usize| values[k % values.len()].replace('K', &(k % 4 + 1).to_string());
    for (i, a) in conditions.into_iter().enumerate() {
        for (j, b) in conditions.into_iter().enumerate() {
            let k = i * conditions.len() + j;
            check(Cases {
                conditions: [a, b, conditions[(i + 2 * j + 1) % conditions.len()]],
                values: [k, k + 1, k + 3, k + 6].map(value),
            });
        }
    }
}

fn is_computed(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Values { .. })
}

/// COND-04: a `cond` in which nothing asks for `(entered?)` gives what the `if` in each other give, wherever it stands.
#[test]
fn a_cond_is_its_stairs() {
    each_with(CONDITIONS, &VALUES, |of| {
        for place in PLACES {
            let [cond, stairs] = [of.cond(), of.stairs()].map(|form| place.replace("HERE", &form));
            let outcome = answer(&cond);
            assert!(is_computed(&outcome), "{cond}: {outcome:?}");
            assert_eq!(outcome, answer(&stairs), "{cond}");
        }
    });
}

/// COND-03, ENTER-16: its cases lie side by side, as the branches of a `match` over which of them holds.
#[test]
fn the_cases_lie_side_by_side() {
    let cases = "(defenum Case (A) (B) (C) (D))";
    each_with(CONDITIONS, &ASKING, |of| {
        let ([a, b, c], [x, y, z, last]) = (&of.conditions, &of.values);
        let which = format!("(if {a} (A) (if {b} (B) (if {c} (C) (D))))");
        let branches = format!("((A) {x}) ((B) {y}) ((C) {z}) ((D) {last})");
        let forms = [of.cond(), format!("(match {which} {branches})")];
        for place in PLACES {
            let [cond, other] = forms
                .each_ref()
                .map(|form| format!("{cases} {}", place.replace("HERE", form)));
            let outcome = answer(&cond);
            assert!(is_computed(&outcome), "{cond}: {outcome:?}");
            assert_eq!(outcome, answer(&other), "{cond}");
        }
    });
}

/// COND-03, FAIL-06: in a tick in which a condition has no value no case is settled on, so the first one goes on afterwards
/// as if there had been no such tick.
#[test]
fn a_tick_without_a_condition_enters_nothing() {
    let values = |text: &str| match answer(text) {
        Outcome::Values { ticks, .. } => ticks.into_iter().map(|tick| tick.value),
        other => panic!("{text}: {other:?}"),
    };
    let program = |cases: &str| format!("(let [t (+ (prev t 0) 1)] (cond {cases} :else 30))");
    for value in [
        "(if (entered?) 1 2)",
        "(if (if (entered?) (< t 3) false) 1 t)",
    ] {
        let always: Vec<_> = values(&program(&format!("(true {value})"))).collect();
        for lacking in ["_", "(raise \"x\")", "(if (< t 99) (raise \"x\") true)"] {
            for others in ["", "(false 40)", "((= t 99) (if (entered?) 1 2))"] {
                let cases = format!("((= (mod t 3) 1) {value}) {others} ({lacking} 20)");
                for (tick, value) in values(&program(&cases)).enumerate() {
                    let goes_on = always[tick].clone().filter(|_| tick % 3 == 0);
                    assert_eq!(value, goes_on, "{cases}: {tick}");
                }
            }
        }
    }
}

/// COND-03: an `(entered?)` in a condition reads the context around the `cond`, wherever the condition stands.
#[test]
fn a_condition_stands_in_no_case() {
    for before in ["", "((= t 1) 5)", "((= (mod t 3) 1) 5) (false 6)"] {
        for asks in ["E", "(and E (< t 7))"] {
            let cond = format!("(cond {before} ({asks} 1) (E 2) :else (if (entered?) 3 4))");
            let there = cond.replace('E', "(entered?)");
            let around = format!("(let [e (entered?)] {})", cond.replace('E', "e"));
            for place in PLACES {
                let [there, around] = [&there, &around].map(|form| place.replace("HERE", form));
                let outcome = answer(&there);
                assert!(is_computed(&outcome), "{there}: {outcome:?}");
                assert_eq!(outcome, answer(&around), "{there}");
            }
        }
    }
}

/// COND-07: a swap from the `if` in each other to the `cond`, or back, changes nothing, also where it stands in another
/// place of the cycle of its cases.
#[test]
fn a_swap_between_a_cond_and_its_stairs_changes_nothing() {
    each_with(CONDITIONS, &VALUES, |of| {
        for place in PLACES {
            let [cond, stairs] = [of.cond(), of.stairs()].map(|form| place.replace("HERE", &form));
            let stays = answer(&cond);
            for (old, new) in [(&cond, &stairs), (&stairs, &cond)] {
                for tick in [2, 5] {
                    let text = format!("{old}\n;; === swap {tick}\n{new}");
                    assert_eq!(answer(&text), stays, "{text}");
                }
            }
        }
    });
}

/// COND-03, COND-07: a swap from one `cond` to the same one goes on with the bits of its cases, and with what its
/// conditions know of the context around it.
#[test]
fn a_swap_to_the_same_cond_enters_nothing() {
    let check = |of: Cases<'_>| {
        for place in PLACES {
            let text = place.replace("HERE", &of.cond());
            let stays = answer(&text);
            assert!(is_computed(&stays), "{text}: {stays:?}");
            for tick in [2, 5] {
                let text = format!("{text}\n;; === swap {tick}\n{text}");
                assert_eq!(answer(&text), stays, "{text}");
            }
        }
    };
    each_with(CONDITIONS, &ASKING, check);
    each_with(ASKING_CONDITIONS, &ASKING, check);
    each_with(ASKING_CONDITIONS, &VALUES, check);
}

/// COND-07, ENTER-08: where a `cond` runs in every tick and its first case never holds, the branch in which the second
/// condition lies in the stairs is entered when what is around the `cond` is. So a swap to the `cond` changes nothing
/// for a condition that asks, not even for one that has yet to see it.
#[test]
fn a_condition_goes_on_from_the_stairs_to_the_cond() {
    each_with(ASKING_CONDITIONS, &VALUES, |mut of| {
        of.conditions = ["false", of.conditions[0], "false"];
        for place in [0, 1, 4, 5].map(|k| PLACES[k]) {
            let [cond, stairs] = [of.cond(), of.stairs()].map(|form| place.replace("HERE", &form));
            let stays = answer(&stairs);
            assert_eq!(answer(&cond), stays, "{cond}");
            for tick in [2, 3, 5, 6] {
                let text = format!("{stairs}\n;; === swap {tick}\n{cond}");
                assert_eq!(answer(&text), stays, "{text}");
            }
        }
    });
}

/// ENTER-08, ENTER-13, SWAP-12: what the body of an `every-when` has seen in an operator that a condition calls goes
/// with a swap, also in the tick in which a reset takes its value; where the new version has no such call, it is lost.
#[test]
fn a_called_operator_goes_on_with_what_it_has_seen() {
    let asks = "(defop asks [(t Int)] -> Bool (every-when (= (mod t 4) 2) (entered?)))";
    let form = "(cond ((= (mod t 5) 0) 1) ((asks t) 2) :else (if (entered?) 3 4))";
    for place in [0, 2, 4].map(|k| PLACES[k]) {
        let text = format!("{asks} {}", place.replace("HERE", form));
        let stays = answer(&text);
        assert!(is_computed(&stays), "{text}: {stays:?}");
        let other = place.replace("HERE", "(+ t 100)");
        for tick in 2..7 {
            let same = format!("{text}\n;; === swap {tick}\n{text}");
            assert_eq!(answer(&same), stays, "{same}");
            let lost = format!("{text}\n;; === swap {tick}\n{other}");
            assert_eq!(answer(&lost), stays, "{lost}");
            let confirmed = lost.replace(&format!("swap {tick}"), &format!("swap {tick} confirm"));
            assert_ne!(answer(&confirmed), stays, "{confirmed}");
        }
    }
}

/// COND-08, LET-11: a binding or a definition hides the word, and a call of it is a call of what is bound.
#[test]
fn a_binding_hides_a_cond() {
    let ways = [
        "(let [NAME (fn [a b] (+ a b))] (NAME 1 2))",
        "(defop NAME [(a Int) (b Int)] -> Int (+ a b)) (NAME 1 2)",
        "(let [t 2 NAME t] (+ NAME 1))",
    ];
    for way in ways {
        let hidden = answer(&way.replace("NAME", "cond"));
        assert!(is_computed(&hidden), "{way}: {hidden:?}");
        assert_eq!(hidden, answer(&way.replace("NAME", "other")), "{way}");
    }
}

fn findings(text: &str) -> Vec<Finding> {
    match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    }
}

/// COND-01, COND-05: however else a `cond` is written, it is wrong in the same way, and what is wrong in it is found all
/// the same (FIND-09).
#[test]
fn a_cond_is_written_in_one_way() {
    let first = findings("(cond)");
    let has = |all: &[Finding]| first.iter().all(|of| all.contains(of));
    for parts in [
        ":else 1",
        "(true 1)",
        "(true 1) 2",
        "(true 1) (false 2)",
        "(true 1 2) :else 3",
        "true 1 :else 2",
        "(:else 1) :else 2",
        "(true 1) :else",
        "(true 1) :else 2 3",
        "(true 1) :otherwise 2",
        "(true 1) :else 2 (false 3)",
    ] {
        assert!(has(&findings(&format!("(cond {parts})"))), "{parts}");
        let inside = findings(&format!("(cond [(+ 1 true)] {parts})"));
        assert!(has(&inside), "{parts}");
        assert!(inside.iter().any(|of| !first.contains(of)), "{parts}");
    }
}

/// COND-06: its cases get their type together, as the branches of a `match` do, and each finding stands in the line of
/// its case.
#[test]
fn the_types_of_all_cases_are_compared() {
    const OF_A_TYPE: [&str; 5] = ["1", "0.5", "true", "\"a\"", "(vec2 0.0 1.0)"];
    let (mut wrong, mut stopped, count) = (0, 0, OF_A_TYPE.len());
    for k in 0..count.pow(4) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|at| OF_A_TYPE[k / count.pow(at) % count]);
        for around in ["(let [x HERE] [x x])", "(not HERE)", "(+ 0.5 HERE)"] {
            let program = |form: String| {
                let form = around.replace("HERE", &form);
                answer(&format!("(defenum Case (A) (B) (C) (D)) {form}"))
            };
            let cond = format!("(cond (false {a})\n(false {b})\n(false {c})\n:else {d})");
            let as_a_match = format!("(match (D) ((A) {a})\n((B) {b})\n((C) {c})\n((D) {d}))");
            let outcome = program(cond.clone());
            // A number that does not fit has any type from there on, and the model compares the cases behind it with
            // nothing (#752).
            if matches!(&outcome, Outcome::Stop { reason, .. } if *reason == "fault of the model") {
                stopped += 1;
                continue;
            }
            wrong += usize::from(matches!(outcome, Outcome::Error { .. }));
            assert_eq!(outcome, program(as_a_match), "{cond}");
        }
    }
    assert!(wrong > stopped, "{wrong} {stopped}");
}
