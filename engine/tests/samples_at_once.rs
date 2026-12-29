//! Islands in the clock of samples whose ticks are computed as a kernel, many one after the other (`Blocks::samples`): a
//! program gives what it gives without that. What that is, is not stated here (AGENTS.md rule 30).

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

/// Without the kernels of samples, all else as ever.
const WALKED: Blocks = Blocks {
    from: 256,
    threads: 1,
    for_a_part: 1,
    rounds: 16,
    stands: true,
    samples: false,
    ahead: true,
};

const AT_ONCE: Blocks = Blocks {
    samples: true,
    ..WALKED
};

/// The operators that the bodies call.
const DEFOPS: &str = "\
(defop saw [(freq Float)] -> Float
  (let [ph (fract (+ (prev ph 0.0) (/ freq tick-rate)))] (- (* 2.0 ph) 1.0)))
(defop low [(x Float) (a Float)] -> Float
  (let [y (+ (prev y 0.0) (* a (- x (prev y 0.0))))] y))
(defop voice [(f Float) (gate Bool)] -> Float
  (let [env (if gate (min 1.0 (+ (prev env 0.0) 0.01)) (* 0.99 (prev env 0.0)))]
    (* env (low (saw f) 0.2))))
(defop count-up [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop pair [(x Float)] -> Vec2 (let [v (+ (* 0.9 (prev v (vec2 0.0 1.0))) (vec2 x (* x x)))] v))
";

/// An island with this body, whose value it sends as an event of each tick, and `main`, which shows them all. The island
/// reads an event that `main` sends every so many ticks, if it does, and a value of an island with a slow clock.
fn island(clock: &str, body: &str, taps: usize) -> String {
    let (counts, taps) = match taps {
        0 => ("0", String::new()),
        _ => (
            "(count (port main tap :read :all))",
            format!("(when (= (mod q {taps}) 0) (send 1 -> tap))"),
        ),
    };
    format!(
        "{DEFOPS}(AudioOut boxen)
(defisland slow :tick 30 :out [(w Float :init 0.5)] (let [c (+ (prev c 0.0) 0.37)] (send (fract c) -> w)))
(defisland klang {clock} :in [(w Float :from slow)] :out [(all (Events Float)) (last Float :init 0.0)]
  (let [n (+ (prev n 0) (+ 1 {counts})) x (- (fract (* (float n) 0.0317)) 0.5) t (saw 310.0)
        out {body}]
    (do (send out -> all) (when (> x -0.2) (send (* 0.5 out) -> last)) (output boxen out))))
(let [q (+ (prev q 0) 1)] (do {taps} (for-each [e (port klang all)] (vec2 e (port klang last)))))"
    )
}

/// In a block that fits the ticks of `main` and in some that do not.
const CLOCKS: [&str; 3] = [
    ":tick 6000 :block 100",
    ":tick 44100 :block 441",
    ":tick 4800 :block 20",
];

/// The same with fewer ticks.
const SLOW: [&str; 3] = [
    ":tick 3000 :block 50",
    ":tick 2400 :block 20",
    ":tick 3000 :block 64",
];

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

fn both_ways(text: &str, ticks: usize) -> Outcome {
    let program = Program::new(text);
    let recording = Recording::of_block(text, ticks);
    let walked = run_in_blocks(&program, &recording, WALKED);
    let at_once = run_in_blocks(&program, &recording, AT_ONCE);
    assert_eq!(shown(&at_once), shown(&walked), "{text}");
    walked
}

const BODIES: &[&str] = &[
    "x",
    "(voice 220.0 (< x 0.2))",
    "(+ (voice 220.0 (< x 0.2)) (voice 330.0 (> x 0.1)))",
    // State that a condition takes away.
    "(reset-when (> x 0.48) (low t 0.1))",
    "(reset-when (> x 0.48) (float (count-up)))",
    // A branch computes only where it is taken, and what stands in it holds on.
    "(if (> x 0.0) (let [c (+ (prev c 0.0) 1.0)] c) (let [d (+ (prev d 0.0) t)] d))",
    "(cond ((> x 0.3) (let [c (+ (prev c 0.0) 1.0)] c)) ((> x 0.0) t) :else (if (entered?) 1.0 0.0))",
    "(if (entered?) 1.0 0.0)",
    "(reset-when (> x 0.4) (if (entered?) 1.0 0.0))",
    "(reset-when (> x 0.4) (if (> x 0.45) (if (entered?) 1.0 0.5) 0.0))",
    // What runs only now and then.
    "(every-when (> x 0.4) t)",
    "(every-when (> x 0.4) (float (count-up)))",
    "(every-when (> x 0.4) (if (entered?) 1.0 0.0))",
    "(every-when (> x 0.4) tick-rate)",
    "(every-when (< t 0.0) (every-when (> x 0.0) (float (count-up))))",
    "(if (> x 0.2) (every-when (> t 0.0) x) 0.0)",
    "(reset-when (> x 0.45) (every-when (> t 0.0) (float (count-up))))",
    "(if (pulse-every 7) 1.0 0.0)",
    "(reset-when (> x 0.45) (if (pulse-every 5) x 0.0))",
    "(if (> x 0.0) (if (pulse-every 5) x 0.0) 1.0)",
    "(every-when (pulse-every 16) x)",
    // Chance and the like.
    "(random)",
    "(random 3)",
    "(- (random 1 n) (random 2 n))",
    "(float (hash n 4))",
    "(noise2 (vec2 x t))",
    "(noise2 (vec2 x t) :seed 5)",
    "(noise3 (vec3 x t 0.5) :seed 5)",
    // Vectors and records.
    "(let [v (pair x)] (+ v.x v.y))",
    "(length (pair x))",
    // Whole numbers.
    "(float (mod n 17))",
    "(float (let [m (mod (+ (* 5 (prev m 1)) 3) 64)] m))",
    "(float (clamp (- n 900) -5 5))",
    "(float (round-int (* 10.0 x)))",
    // The functions.
    "(+ (sin x) (cos t) (tan x) (exp x) (abs t) (sqrt (abs x)) (floor t) (ceil x) (round t))",
    "(+ (atan2 x t) (pow (abs x) 0.3) (asin x) (acos t) (atan x) (log (+ 1.0 (abs x))))",
    "(clamp (* 3.0 t) -0.5 x)",
    "(mix t x 0.25)",
    "(smoothstep -0.3 0.3 x)",
    "(select (> x 0.0) x t)",
    // What is not finite does not come into a cell nor out of an island.
    "(low (/ 1.0 (- x x)) 0.1)",
    "(low (/ x (max 0.0 t)) 0.1)",
    "(/ x (max 0.0 t))",
    "(sqrt x)",
    "(let [q (+ (prev q 1.0) (/ x (max 0.0 t)))] q)",
    "(if (> x 0.0) (/ 1.0 0.0) x)",
    "(let [g (* 1.5 (prev g 1.0))] g)",
    // Operators with state.
    "(smooth t 0.01)",
    "(let [p (prev x 0.0) q (prev p 0.0)] (- p q))",
    // What comes from another island.
    "(low t w)",
    "(every-when (> x 0.4) (smooth t 0.01))",
    "(every-when (= (mod n 3) 0) (smooth (float n) 0.1))",
    "(every-when (pulse-every 5) (smooth t x))",
    "(reset-when (> x 0.45) (every-when (= (mod n 3) 0) (smooth x 0.01)))",
    "(if (> w 0.5) (let [c (+ (prev c 0.0) w)] c) 1.0)",
    "(if (changed? (> x 0.0)) 1.0 0.0)",
];

/// Bodies with the same state, each of which can take the place of another one. In them `R`, `A` and `B` stand for the
/// conditions of [`CONDITIONS`].
const VERSIONS: &[&[&str]] = &[
    &[
        "(reset-when R (if A (let [c (+ (prev c 0.0) 1.0)] c) -1.0))",
        "(reset-when R (if A (let [c (+ (prev c 0.0) 2.0)] c) -1.0))",
    ],
    &[
        "(reset-when R (if A (if B (if (entered?) 1.0 0.5) 0.2) 0.0))",
        "(reset-when R (if A (if B (if (entered?) 1.0 0.5) (if (entered?) 0.3 0.2)) (if (entered?) 0.1 0.0)))",
    ],
    &[
        "(if A (if B (if (entered?) 1.0 0.5) 0.2) 0.0)",
        "(if A (if B 0.5 (if (entered?) 0.3 0.2)) (if (entered?) 0.1 0.0))",
        "(if A (if B 0.5 0.2) 0.0)",
    ],
    &[
        "(every-when B x)",
        "(every-when B (if (entered?) 1.0 x))",
        "(every-when B (/ tick-rate 100.0))",
        "(every-when B (let [c (+ (prev c 0.0) (/ 1.0 tick-rate))] c))",
        "(every-when B (let [c (+ (prev c 0.0) 0.1)] c))",
    ],
    &[
        "(if A (every-when B x) 0.0)",
        "(if A (every-when B (if (entered?) 1.0 x)) 0.0)",
        "(if A (every-when B (/ tick-rate 100.0)) 0.0)",
        "(if A (every-when B (let [c (+ (prev c 0.0) (/ 1.0 tick-rate))] c)) 0.0)",
    ],
    &[
        "(reset-when R (if A (every-when B x) 0.0))",
        "(reset-when R (if A (every-when B (if (entered?) 1.0 x)) 0.0))",
        "(reset-when R (if A (every-when B (/ tick-rate 100.0)) 0.0))",
    ],
    &[
        "(reset-when R (every-when B (let [c (+ (prev c 0.0) 0.1)] c)))",
        "(reset-when R (every-when B (if (entered?) (/ tick-rate 100.0) 0.1)))",
    ],
    &[
        "(reset-when R (if A (if (pulse-every 5) x 0.3) 0.0))",
        "(reset-when R (if A (if (pulse-every 5) 1.0 0.3) 0.0))",
        "(reset-when R (if A (if (pulse-every 5) (if (entered?) 2.0 x) 0.3) 0.0))",
    ],
    &[
        "(if A (if (pulse-every 7) x 0.3) 0.0)",
        "(if A (if (pulse-every 7) t 0.3) 0.0)",
    ],
    &[
        "(low t 0.1)",
        "(low t 0.2)",
        "(low (low t 0.1) 0.1)",
        "(low (/ 1.0 (max 0.0 (- (float n) 40.0))) 0.1)",
    ],
    &[
        "(low (/ 1.0 (max 0.0 (- (float n) 100.0))) 0.1)",
        "(low (/ 1.0 (max 0.0 (- (float n) 400.0))) 0.1)",
    ],
    &[
        "(let [v (+ (prev v (vec2 0.0 1.0)) (vec2 x (/ 1.0 (max 0.0 (- (float n) 90.0)))))] (+ v.x (* 0.01 v.y)))",
        "(let [v (* 0.5 (+ (prev v (vec2 0.0 1.0)) (vec2 x t)))] (+ v.x v.y))",
    ],
    &["(smooth x 0.01)", "(smooth t 0.01)", "(smooth x 0.02)"],
];

/// When state is taken away, and which branches are taken.
const CONDITIONS: [[&str; 3]; 3] = [
    ["(= (mod n 37) 0)", "(> x 0.1)", "(> t 0.0)"],
    ["(= (mod n 23) 5)", "(= (mod n 6) 1)", "(= (mod n 4) 1)"],
    ["(= (mod n 90) 1)", "(< (mod n 60) 25)", "(= (mod n 11) 3)"],
];

#[test]
fn bodies_give_the_same() {
    for (k, body) in BODIES.iter().enumerate() {
        for (of, clock) in CLOCKS.iter().enumerate() {
            let outcome = both_ways(&island(clock, body, (k + of) % 3), 8);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{body}: {outcome:?}"
            );
        }
    }
}

/// Another version of the program takes over what the samples have left (SWAP-01), also what only that one reads.
#[test]
fn another_version_goes_on_with_the_same() {
    let mut number = 0;
    for bodies in VERSIONS {
        for (first, then) in bodies
            .iter()
            .flat_map(|a| bodies.iter().map(move |b| (a, b)))
        {
            for [resets, one, other] in CONDITIONS {
                number += 1;
                let version = |body: &str| {
                    let body = body.replace(" R ", &format!(" {resets} "));
                    let body = body
                        .replace(" A ", &format!(" {one} "))
                        .replace(" B ", &format!(" {other} "));
                    island(SLOW[number % 3], &body, number / 3 % 3)
                };
                let swap = 2 + number % 4;
                let text = format!("{}\n;; === swap {swap}\n{}", version(first), version(then));
                let outcome = both_ways(&text, 8);
                assert!(
                    matches!(outcome, Outcome::Values { .. }),
                    "{text}: {outcome:?}"
                );
            }
        }
    }
}

/// A read of events that no sample has run is none for the version after it, which reads them at another offset; one that
/// has run is one (ISLAND-33, SWAP-01).
#[test]
fn a_swap_knows_which_reads_of_events_have_run() {
    let first = [
        "(if (< n 0) (count (port s e :offset 3)) 0)",
        "(if (< n 0) (count (port s e :offset 3)) (count (port s e :offset 40)))",
        "(if (> n 50) (count (port s e :offset 3)) 0)",
        "(if (> n 50) (count (port s e :offset 3)) (count (port s e :offset 40)))",
        "(if (= n 90) (if (fired? (port s e :offset 3)) 1 0) 0)",
        "(if (= (mod n 7) 9) (count (port s e :offset 3)) (count (port s e)))",
    ];
    let then = ["(count (port s e :offset 60))", "(count (port s e))"];
    for (first, then) in first.iter().flat_map(|a| then.iter().map(move |b| (a, b))) {
        let version = |reads: &str| {
            format!(
                "(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))\n\
                 (defisland k :tick 6000 :block 50 :out [(m Int :init 0)]\n\
                 (let [n (+ (prev n 0) 1) c (+ (prev c 0) {reads})] (send c -> m)))\n\
                 (port k m)"
            )
        };
        for swap in 1..5 {
            let text = format!("{}\n;; === swap {swap}\n{}", version(first), version(then));
            both_ways(&text, 9);
        }
    }
}
