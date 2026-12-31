//! Elements of a `for-each` that the CPU computes in blocks, on one thread or on several (`Blocks`): a program gives
//! what it gives without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/elements.rs"]
mod elements;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};
use std::time::Duration;

/// All in blocks that can be, or, with the last, what is worth it.
const WAYS: [Blocks; 3] = [
    Blocks {
        from: 1,
        threads: 1,
        for_a_part: 0,
        rounds: 0,
        stands: false,
        samples: false,
        ahead: false,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    },
    Blocks {
        from: 1,
        threads: 3,
        for_a_part: 0,
        rounds: 0,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    },
    Blocks {
        from: 256,
        threads: 2,
        for_a_part: 1,
        rounds: 16,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    },
];

/// What the program gives without blocks, if it gives the same with them, to the bit: 0.0 is not -0.0.
fn every_way(text: &str, ticks: usize) -> Outcome {
    let program = Program::new(text);
    let recording = Recording::of_block(text, ticks);
    let without = run_in_blocks(&program, &recording, Blocks::NONE);
    for blocks in WAYS {
        let with = run_in_blocks(&program, &recording, blocks);
        assert_eq!(
            format!("{with:?}"),
            format!("{without:?}"),
            "{blocks:?} {text}"
        );
    }
    without
}

/// So that a mistake in what the programs share does not go unnoticed.
fn most_give_values(outcomes: Vec<Outcome>) {
    let gives = |outcome: &&Outcome| matches!(outcome, Outcome::Values { .. });
    let values = outcomes.iter().filter(gives).count();
    assert!(
        values * 4 > outcomes.len() * 3,
        "{values} of {}",
        outcomes.len()
    );
}

/// EACH-02, EACH-12, EACH-16: each element has its value and its state, also where others come and go and where they change
/// their places.
#[test]
fn blocks_give_what_the_body_gives() {
    let outcomes = elements::programs().map(|text| every_way(&text, 8));
    most_give_values(outcomes.collect());
}

/// EFFECT-16, LET-05: what an element does beside giving a value happens in each way, in the same order.
#[test]
fn elements_have_their_effects() {
    for body in [
        "(do (send x -> p) (+ x 1))",
        "(do (sequence (send x -> p) (wait 0.02) (send (* 10 x) -> p)) 0)",
        "(if (= (mod x 2) 0) (do (when (< x n) (send n -> p)) x) (* 2 x))",
        "(let [h (+ (prev h x) (do (send n -> p) x))] h)",
        "(reset-when (= n 3) (send x -> p) x)",
        "(every-when (= n 3) (send x -> p) x)",
    ] {
        let text =
            format!("(let [n (+ (prev n 0) 1)] (for-each [x (range (mod (* 3 n) 5))] {body}))");
        let Outcome::Values { ticks, .. } = every_way(&text, 9) else {
            panic!("{text}: no values");
        };
        assert!(ticks.iter().any(|tick| !tick.effects.is_empty()), "{text}");
    }
}

/// FAIL-02, FAIL-12: where a value from outside lacks, only the elements that need it lack theirs, and what they keep stays.
#[test]
fn elements_lack_what_they_need_from_outside() {
    let mut outcomes = Vec::new();
    for outside in [
        "(if (= (mod n 3) 1) (raise \"x\") n)",
        "(if (< n 4) _ n)",
        "(if (> n 4) (raise \"x\") n)",
        "(+ n _)",
    ] {
        for body in [
            "(+ a x)",
            "(if (= (mod x 2) 0) (+ a x) x)",
            "(let [h (+ (prev h x) a)] h)",
            "(let [h (+ (prev h x) (if (< x 20) a 1))] h)",
            "(let [h (+ (prev h a) 1)] h)",
            "(or-else (Some x) a)",
        ] {
            for gives in ["(sum xs)", "(last! xs)", "(at! xs 3)", "(count xs)"] {
                let text = format!(
                    "(let [n (+ (prev n 0) 1) a {outside} xs (for-each [x (range 60)] {body})] (try {gives} :else -1))"
                );
                outcomes.push(every_way(&text, 8));
            }
        }
    }
    most_give_values(outcomes);
}

/// SWAP-01: another version takes over the state that the blocks have written down, and the walk what they have.
#[test]
fn another_version_finds_the_state() {
    let changes = [
        ("0.2)", "0.1)"),
        ("(+ by h)", "(+ h h)"),
        ("(range 5)", "(range 6)"),
        ("(+ (prev h x) n)", "(+ (prev h x) n n)"),
        ("(entered?)", "(not (entered?))"),
    ];
    let outcomes = elements::programs().enumerate().map(|(k, before)| {
        // A script and another version do not go together.
        let (before, _) = before.split_once(";; @").expect("a Control is set");
        let mut changed = changes.iter().rev().filter(|(old, _)| before.contains(old));
        let (old, new) = changed.next().expect("it changes something");
        let after = before.replace(old, new);
        let how = ["swap", "restart"][k % 2];
        every_way(&format!("{before};; === {how} 4\n{after}"), 7)
    });
    most_give_values(outcomes.collect());
}

/// The same where there are so many elements that the engine takes the blocks by itself, and the walk again where
/// there are fewer, where something in them stands and where a cell does not take a number. It goes over more ticks than one
/// of the two ways is taken without a look.
#[test]
fn many_elements_take_the_way_that_is_worth_it() {
    let program = |body: &str| {
        format!(
            "(defop soft [(x Float)] -> Float (* 2.0 (smooth (sin x) 0.2)))
             (defop still [(x Int)] -> Int (fold x (range 4) (fn [a k] (mod (* 7 (+ a k)) 101))))
             (Control many :default 1500)
             (let [n (+ (prev n 0) 1) t (float n) on (< (mod n 40) 20)
                   xs (for-each [x (range (control many))] {body})]
               [(sum xs) (or-else (first xs) (* 0 (sum xs))) (or-else (last xs) (* 0 (sum xs)))])
             ;; @ 30 many 200
             ;; @ 40 many 2500"
        )
    };
    for body in [
        "(int (* 1000.0 (soft (* t (cos (float x))))))",
        "(+ x (let [h (mod (+ (prev h x) (int (* 9.0 (cos (* t (cos (float x))))))) 97)] h))",
        "(+ (still x) (let [h (mod (+ (prev h x) n) 97)] h))",
        "(+ (still (if on x n)) (int (* 9.0 (cos (* t (cos (float x)))))))",
        "(int (sin (+ (cos t) (/ 1.0 (float (- (+ x n) 2550))))))",
        "(let [h (+ (* 0.5 (prev h 1.0)) (/ 1.0 (float (- (+ x n) 2550))))] (int (* 1000.0 h)))",
        "(let [h (+ (* 0.5 (prev h (/ 1.0 0.0))) (float x))] (int h))",
    ] {
        let outcome = every_way(&program(body), 90);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    }
}

/// FINITE-05: what is written down together with a cell does not hide that it would get a number that is not finite.
#[test]
fn a_cell_beside_others_takes_no_number_that_is_not_finite() {
    let program = |caught: &str, body: &str| {
        format!(
            "(defenum Lamp (On (a Float) (b Float)) (Off))
             (let [n (+ (prev n 0) 1) odd (if (= n 3) (/ 1.0 0.0) 1.0)]
               (for-each [i (range 5)]
                 (let [x (float i) l (if (< (mod (+ i n) 4) 2) (On {caught}) (Off))]
                   {body})))"
        )
    };
    let read = "((On a b) (vec2 (prev a 1.0) (prev b 2.0))) (_ (vec2 x x))";
    for body in [
        format!("(match l {read})"),
        format!("(xfade l :time 0.05 {read})"),
        format!("(xfade l :time 0.05 :inactive :reset {read})"),
        "(xfade l :time 0.05 ((On a b) (vec2 a b)) (_ (vec2 x x)))".into(),
    ] {
        for caught in ["(* odd x) x", "x (* odd x)"] {
            let outcome = every_way(&program(caught, &body), 8);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{caught} {body} {outcome:?}"
            );
        }
    }
}
