//! Loops outside a GPU body that the CPU computes as kernels (`Blocks::rounds`): a program gives what it gives
//! without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/long.rs"]
mod long;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// What the program gives without kernels for its loops, if it gives the same with them, alone and beside
/// rasters in blocks.
fn both_ways(text: &str, ticks: usize, rounds: usize) -> Outcome {
    let (program, recording) = (Program::new(text), Recording::ticks(ticks));
    let without = run_in_blocks(&program, &recording, Blocks::NONE);
    for from in [1, usize::MAX] {
        for for_a_part in [0, 1] {
            let blocks = Blocks {
                from,
                threads: 1,
                for_a_part,
                rounds,
            };
            let with = run_in_blocks(&program, &recording, blocks);
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
    without
}

/// COLL-30 to COLL-45: the value of a loop is the same, and the engine stops at the same programs for the same
/// reason, such as a number that is not finite where a round needs it (IF-02).
#[test]
fn kernels_give_what_the_rounds_give() {
    for text in long::programs().chain(long::others()) {
        both_ways(&text, 5, 0);
    }
}

/// The same for loops of so many rounds that they are kernels unasked.
#[test]
fn long_loops_give_the_same() {
    let loops = [
        "(fold h (range 200) (fn [a i] (+ (* 0.9 a) (* 0.01 (float i)))))",
        "(iterate (vec2 h 1.0) 200 (fn [v i] (vec2 (+ v.x (* 0.1 v.y)) (- v.y (* 0.1 v.x)))))",
        "(iterate-until h (fn [a i] (+ a 0.5)) (fn [a] (< 90.0 a)) :max 400)",
        "(iterate h 200 (fn [a i] (if (< i 199) (* a 1.01) (- a bad))))",
        "(iterate h 200 (fn [a i] (if (< i 900) (* a 1.01) (- a bad))))",
        "(for-each [k (range 3)] (iterate (+ h (float k)) (* 90 k) (fn [a i] (* 0.99 (+ a far)))))",
        "(fold [h 1.0] (range 60) (fn [a i] (for-each [x a] (+ (* 0.5 x) h))))",
    ];
    for text in loops {
        let text = format!(
            "(let [h (+ (prev h 0.0) 0.25) zero 0.0 bad (/ 1.0 zero) far (if (< h 1.0) h (* h h))] {text})"
        );
        let outcome = both_ways(&text, 5, Blocks::default().rounds);
        let is_known = matches!(outcome, Outcome::Values { .. } | Outcome::Stop { .. });
        assert!(is_known, "{text}: {outcome:?}");
        let as_ever = run_in_blocks(
            &Program::new(&text),
            &Recording::ticks(5),
            Blocks::default(),
        );
        assert_eq!(shown(&as_ever), shown(&outcome), "{text}");
    }
}
