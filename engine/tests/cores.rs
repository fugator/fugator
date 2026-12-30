//! Islands whose ticks begin at the same time and are computed beside each other, on several threads: a program gives what it
//! gives on one. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;

use std::time::Duration;

use device::StepByStep;
use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run, run_in_blocks, run_on};

/// Every island is worth a thread.
fn on(threads: usize) -> Blocks {
    Blocks {
        threads,
        beside: Duration::ZERO,
        ..Blocks::NONE
    }
}

/// What the program gives on one thread, if it gives the same on several, to the bit.
fn both_ways(text: &str, ticks: usize) -> Outcome {
    let recording = Recording::of_block(text, ticks);
    let program = Program::new(text);
    let alone = run_in_blocks(&program, &recording, Blocks::NONE);
    for threads in [2, 5] {
        let beside = run_in_blocks(&program, &recording, on(threads));
        assert_eq!(
            format!("{beside:?}"),
            format!("{alone:?}"),
            "{threads} {text}"
        );
    }
    alone
}

/// Bodies of an island with the outputs `n`, an `Int`, `x`, a `Float`, and `e`, events with an `Int`. They read what another
/// one, `OTHER`, sends.
const BODIES: &[&str] = &[
    "(let [c (+ (prev c 0) 1)] (send c -> n) (when (= (mod c 3) 0) (send c -> e)))",
    "(let [s (+ (* 0.9 (prev s 0.0)) (port OTHER x))] (send (+ (sin s) 1.0) -> x))",
    "(for-each [w (port OTHER e)] (send (+ w 1) -> e)) (send (count (port OTHER e)) -> n)",
    "(send (random) -> x) (send (int (* 100.0 (random))) -> n)",
    "(send (mod (+ (* 3 (port OTHER n)) 1) 1000) -> n) (send (random) -> x) (send (osc \"/n\" (port OTHER x)) -> o)",
    "(let [xs (for-each [k (range 40)] (let [n (mod (+ (prev n k) (port OTHER n) 1) 1000)] n))] \
       (send (mod (fold 0 xs (fn [a k] (+ a k))) 1000) -> n) \
       (send (fold 0.0 xs (fn [a k] (+ (* a 0.5) (sin (float k))))) -> x))",
    "(let [p (for-each [y (prev p (pool Float :capacity 30 :init (fn [k] (float k)) :domain :cpu))] \
               (+ (* 0.9 y) (port OTHER x))) \
           s (fold 0.0 p (fn [a y] (+ (* 0.5 a) y)))] \
       (send s -> x) (send (int s) -> n))",
    "(Save z (+ (stored z) (port OTHER n) 1)) (send (stored z) -> n)",
];

/// The next of some numbers that look random, below this one.
fn next(seed: &mut u64, below: usize) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (*seed >> 33) as usize % below
}

/// Three to five islands, most of them with one clock, each reading one of the others or itself.
fn program(seed: &mut u64) -> String {
    let count = 3 + next(seed, 3);
    let clock = ["60", "50", "120", "(block 8 :of 480)"][next(seed, 4)];
    let mut text = "(OscOut q :address \"127.0.0.1\" :port 9)\n\
         (Stored z :type Int :else 0)\n"
        .to_string();
    let mut saves = false;
    for k in 0..count {
        let clock = [clock, clock, clock, "60", ":display"][next(seed, 5)];
        let mut body = BODIES[next(seed, BODIES.len())];
        // Only one of them may write it.
        if body.contains("Save") && std::mem::replace(&mut saves, true) {
            body = BODIES[0];
        }
        let body = body.replace("OTHER", &format!("i{}", next(seed, count)));
        text += &format!(
            "(defisland i{k} :tick {clock} :out [(n Int :init 0) (x Float :init 0.5) (e (Events Int)) (o (Events OscMessage) :to q)] {body})\n"
        );
    }
    let reads = (0..count).map(|k| format!("(port i{k} n) (int (* 1000.0 (port i{k} x)))"));
    text + &format!("[{}]", reads.collect::<Vec<_>>().join(" "))
}

/// ISLAND-04, ISLAND-25: ticks of the same time do not read each other, so it says nothing which of them is computed first,
/// also when several are at once.
#[test]
fn islands_beside_each_other_give_the_same() {
    let mut seed = 1149;
    let mut values = 0;
    for _ in 0..150 {
        let outcome = both_ways(&program(&mut seed), 25);
        values += usize::from(matches!(outcome, Outcome::Values { .. }));
    }
    assert_eq!(values, 150);
}

/// ISLAND-04 with SWAP-01 and STORE-21: also over a swap and a restart, at which all of their clocks have a tick.
#[test]
fn also_over_a_swap_and_a_restart() {
    let mut seed = 4;
    let mut values = 0;
    for _ in 0..60 {
        let old = program(&mut seed);
        let new = old.replacen("* 1000.0", "* 10.0", 2);
        let text = format!("{old}\n;; === swap 7\n{new}\n;; === restart 12\n{new}");
        let outcome = both_ways(&text, 20);
        values += usize::from(matches!(outcome, Outcome::Values { .. }));
    }
    assert_eq!(values, 60);
}

/// ISLAND-04: where some of them stop the program, it stops at the one that comes first by its name, however long that one
/// takes.
#[test]
fn the_first_one_by_its_name_stops_the_program() {
    let slow = "(fold 0 (range 30000) (fn [a k] (mod (+ (* a 3) k) 7)))";
    let too_much = "(count (range 1000000000))";
    let island = |name: &str, body: &str| {
        format!("(defisland {name} :tick 60 :out [(n Int :init 0)] (send {body} -> n))\n")
    };
    for text in [
        island("b", too_much)
            + &island("a", &format!("(+ {slow} {too_much})"))
            + "(+ (port a n) (port b n))",
        island("a", slow)
            + &island("b", &format!("(+ {slow} {too_much})"))
            + &island("c", too_much)
            + "(+ (port a n) (port b n) (port c n))",
    ] {
        let outcome = both_ways(&text, 5);
        assert!(matches!(outcome, Outcome::Stop { .. }), "{outcome:?}");
    }
}

/// ISLAND-22: a block of ticks begins at one time, and each of them reads what the one before it has sent. What lies late in
/// the block of the first island stops the program before what lies early in the block of the second one, and `main`
/// comes between them.
#[test]
fn the_ticks_of_a_block_are_one_after_the_other() {
    // The engine stops there for another reason in `z` than in the others.
    let (too_much, unknown) = (
        "(count (range 1000000000))",
        "(count (chars (upper \"ɤ\")))",
    );
    // In which tick each of them comes to that; none does where that never comes.
    for (a, main, z) in [
        (99, 99, 99),
        (13, 99, 9),
        (9, 99, 13),
        (99, 99, 9),
        (99, 1, 9),
        (13, 1, 9),
    ] {
        let island = |name: &str, at: usize, stops: &str| {
            format!(
                "(defisland {name} :tick 480 :block 8 :out [(n Int :init 0) (m Int :init 0)]\n\
                 \u{20} (let [s (+ (port {name} n) 1)]\n\
                 \u{20}   (send s -> n)\n\
                 \u{20}   (send (if (= s {at}) {stops} (port {name} n)) -> m)))\n"
            )
        };
        // Two without blocks are worth a thread each beside them.
        let beside = |name: &str| {
            format!("(defisland {name} :tick 60 :out [(n Int :init 0)] (send 1 -> n))\n")
        };
        let text = island("a", a, too_much)
            + &beside("b")
            + &beside("c")
            + &island("z", z, unknown)
            + &format!(
                "(let [t (+ (prev t -1) 1)]\n\
                 \u{20} [(port a n) (port a m) (port z n) (if (= t {main}) {too_much} 0)])"
            );
        let outcome = both_ways(&text, 6);
        let stops = matches!(outcome, Outcome::Stop { .. });
        assert_eq!(stops, [a, main, z] != [99; 3], "{outcome:?}\n{text}");
    }
}

/// ISLAND-04, GPU-09: while a device computes for `main`, other islands compute beside it, and a program gives what it gives
/// without one.
#[test]
fn islands_compute_beside_a_device() {
    // Each takes far longer than a tick has to for a thread of its own.
    let island = |name: &str, other: &str| {
        format!(
            "(defisland {name} :tick 60 :out [(n Int :init 0)] \
               (send (fold (port {other} n) (range 4000) (fn [a k] (mod (+ (* a 7) k) 1009))) -> n))\n"
        )
    };
    let text = island("a", "b")
        + &island("b", "a")
        + "(let [r (generate (pixels 64 64) (fn [p] (sin (* p.uv.x (float (port a n))))))] \
             [(readback (sum r) 0.0) (float (port b n))])";
    let (program, recording) = (Program::new(&text), Recording::ticks(12));
    let mut device = StepByStep::default();
    let with = run_on(&program, &recording, &mut device);
    assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
    assert_eq!(
        format!("{with:?}"),
        format!("{:?}", run(&program, &recording))
    );
    assert_eq!(device.kernels.len(), 12);
}
