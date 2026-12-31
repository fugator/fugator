//! Loops outside a GPU body that the CPU computes as kernels (`Blocks::rounds`): a program gives what it gives
//! without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;
#[path = "shared/long.rs"]
mod long;

use device::StepByStep;
use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks, run_on};
use std::time::Duration;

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
                stands: true,
                samples: true,
                ahead: true,
                beside: Duration::ZERO,
                apart: Duration::ZERO,
            };
            let with = run_in_blocks(&program, &recording, blocks);
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
    without
}

/// COLL-30 to COLL-45: the value of a loop is the same, also where a number in it is not finite.
#[test]
fn kernels_give_what_the_rounds_give() {
    for text in long::programs().chain(long::others()) {
        both_ways(&text, 5, 0);
    }
}

/// The same for loops of so many rounds that they are kernels unasked, also where a device computes the texels:
/// it has nothing to do with these loops.
#[test]
fn long_loops_give_the_same() {
    let loops = [
        "(fold h (range 200) (fn [a i] (+ (* 0.9 a) (* 0.01 (float i)))))",
        "(iterate (vec2 h 1.0) 200 (fn [v i] (vec2 (+ v.x (* 0.1 v.y)) (- v.y (* 0.1 v.x)))))",
        "(iterate-until h (fn [a i] (+ a 0.5)) (fn [a] (< 90.0 a)) :max 400)",
        "(iterate h 200 (fn [a i] (if (< i 199) (* a 1.01) (- a (/ 1.0 zero)))))",
        "(iterate h 200 (fn [a i] (if (< i 900) (* a 1.01) (- a (/ 1.0 zero)))))",
        "(let [late (* h 3.0)] (iterate h 200 (fn [a i] (if (< i 150) (* a 1.01) (- a late)))))",
        "(let [p (* h 3.0) q (* h 4.0)] (iterate h 90 (fn [a i] (if (= i 2) p (if (= i 5) q (* a 0.9))))))",
        "(for-each [k (range 3)] (iterate (+ h (float k)) (* 90 k) (fn [a i] (* 0.99 (+ a far)))))",
        "(fold [h 1.0] (range 60) (fn [a i] (for-each [x a] (+ (* 0.5 x) h))))",
        // Rasters behind such loops, one of which has a delegate that is too large for a kernel.
        "(let [q (iterate h 16 (fn [a i] (* a 0.9)))] (generate (vox 3 2 1) (fn [p] (let [x (- p.uvw.x 0.5) \
         y (- p.uvw.y 0.5) d (+ (* x x) (* y y)) m (if (< d 0.1) (* q (- 1.0 d)) (* 0.5 d)) \
         n (if (< x y) (+ m (* 0.2 x)) (- m (* 0.3 y)))] (+ (* m n) (- 1.0 (* n n)))))))",
        "(let [q (iterate h 16 (fn [a i] (let [b (+ (* a 0.5) h) c (- (* b b) (/ a 3.0)) d (+ (abs c) (* b h)) \
         e (max (min d c) (- b a)) f (+ (* e d) (- c (* 0.5 b)))] (if (< f h) (+ f (* 0.1 e)) (- 1.0 (/ d 9.0))))))] \
         (generate (vox 3 2 1) (fn [p] (+ q (* p.uvw.x h)))))",
    ];
    for text in loops {
        let text =
            format!("(let [h (+ (prev h 0.0) 0.25) zero 0.0 far (if (< h 1.0) h (* h h))] {text})");
        let outcome = both_ways(&text, 5, Blocks::default().rounds);
        let is_known = matches!(outcome, Outcome::Values { .. } | Outcome::Stop { .. });
        assert!(is_known, "{text}: {outcome:?}");
        let (program, recording) = (Program::new(&text), Recording::ticks(5));
        let as_ever = run_in_blocks(&program, &recording, Blocks::default());
        assert_eq!(shown(&as_ever), shown(&outcome), "{text}");
        let beside_a_device = run_on(&program, &recording, &mut StepByStep::default());
        assert_eq!(shown(&beside_a_device), shown(&outcome), "{text}");
    }
}
