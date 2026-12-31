//! What NaN and the infinities do in a program (`98-finite`): each program is held against another one that says by hand
//! what a cell, a port or a `Stored` keeps. What a program gives is not stated here (AGENTS.md rule 30).

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, Size, run, run_in_blocks};
use std::time::Duration;

const TICKS: usize = 8;

/// One of each kind.
const NOT_FINITE: [&str; 3] = ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)"];

const DEFINED: &str = "(defrecord P (a Float) (v Vec2) (n Int))
(defenum Light (Lamp Float) (Pair Float Vec2) (Dark))
(defisland ear :tick 120 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
";

fn answer(text: &str) -> Outcome {
    let program = Program {
        text,
        size: Size::Of(4, 2),
    };
    run(&program, &Recording::of_block(text, TICKS))
}

/// Each tick to the bit, where every NaN is one value.
fn ticks(text: &str) -> Vec<String> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks.iter().map(|tick| format!("{tick:?}")).collect(),
        other => panic!("{text}: {other:?}"),
    }
}

/// How often the checker finds this.
fn found(code: &str, text: &str) -> usize {
    let (Outcome::Values { findings, .. }
    | Outcome::Error { findings }
    | Outcome::Stop { findings, .. }) = answer(text);
    findings.iter().filter(|of| of.code == code).count()
}

/// Whether two bodies of `main`, in which `t` counts the ticks, give the same whatever `BAD` is.
fn alike(pairs: &[(&str, &str)]) {
    for (one, other) in pairs {
        for bad in NOT_FINITE {
            let of = |body: &str| {
                let body = body.replace("BAD", bad);
                format!("{DEFINED}(let [t (+ (prev t 0) 1)] {body})")
            };
            assert_eq!(ticks(&of(one)), ticks(&of(other)), "{one}\n{other}\n{bad}");
        }
    }
}

/// FINITE-05 to FINITE-07, FINITE-10, FINITE-11, FINITE-16: a cell keeps what it held, each part for itself, and its name
/// shows that in the same tick.
#[test]
fn a_cell_keeps_its_last_finite_value() {
    alike(&[
        (
            "(let [x (if (= t 3) BAD (float t))] [x (prev x 9.0)])",
            "(let [x (if (= t 3) 2.0 (float t))] [x (prev x 9.0)])",
        ),
        (
            "(let [x (+ (prev x 1.0) (if (= t 3) BAD 1.0))] x)",
            "(let [x (+ (prev x 1.0) (if (= t 3) 0.0 1.0))] x)",
        ),
        (
            "(let [v (vec2 (float t) (if (= t 3) BAD 5.0))] (+ v (prev v (vec2 0.0 0.0))))",
            "(let [v (vec2 (if (= t 3) 2.0 (float t)) 5.0)] (+ v (prev v (vec2 0.0 0.0))))",
        ),
        (
            "(let [l [(float t) (if (= t 3) BAD (* 2.0 (float t)))]] [(sum l) (sum (prev l [0.0]))])",
            "(let [l [(float t) (if (= t 3) 4.0 (* 2.0 (float t)))]] [(sum l) (sum (prev l [0.0]))])",
        ),
        (
            "(let [p (P :a (if (= t 3) BAD (float t)) :v (vec2 (float t) 1.0) :n t)] [p (prev p p)])",
            "(let [p (P :a (if (= t 3) 2.0 (float t)) :v (vec2 (float t) 1.0) :n t)] [p (prev p p)])",
        ),
        (
            "(let [m {\"a\" (float t) \"b\" (if (= t 3) BAD (float t))}] [m (prev m m)])",
            "(let [m {\"a\" (float t) \"b\" (if (= t 3) 2.0 (float t))}] [m (prev m m)])",
        ),
        (
            "(let [c (Pair (float t) (vec2 (if (= t 3) BAD (float t)) 1.0))] [c (prev c (Dark))])",
            "(let [c (Pair (float t) (vec2 (if (= t 3) 2.0 (float t)) 1.0))] [c (prev c (Dark))])",
        ),
        (
            "(let [r (generate (rel 1.0) (fn [p] (if (and (= t 3) (= p.px.x 1)) BAD (float (+ t p.px.x)))))] (+ r (prev r r)))",
            "(let [r (generate (rel 1.0) (fn [p] (if (and (= t 3) (= p.px.x 1)) 3.0 (float (+ t p.px.x)))))] (+ r (prev r r)))",
        ),
    ]);
}

/// FINITE-12 to FINITE-15: what was never finite is still the first time, and so it comes from the start value, or is the
/// neutral one where that has nothing finite either.
#[test]
fn what_was_never_finite_comes_from_the_start_value() {
    alike(&[
        (
            "(let [x (if (< t 3) BAD (float t))] (prev x 5.0))",
            "(if (< t 4) 5.0 (float (- t 1)))",
        ),
        (
            "(prev (if (< t 3) 1.0 2.0) BAD)",
            "(prev (if (< t 3) 1.0 2.0) 0.0)",
        ),
        (
            "(let [l [(float t) (if (< t 3) BAD 1.0)]] (prev l [7.0 8.0]))",
            "(let [l [(float t) (if (< t 3) 8.0 1.0)]] (prev l [7.0 8.0]))",
        ),
        (
            "(let [l [(float t) (if (< t 3) BAD 1.0)]] (prev l [7.0]))",
            "(let [l [(float t) (if (< t 3) 0.0 1.0)]] (prev l [7.0]))",
        ),
    ]);
}

/// FINITE-15, PREV-02: the texels of a raster begin with what its start value is, in every part of them. What else reads
/// that raster still sees what it is.
#[test]
fn a_raster_begins_with_its_start_value() {
    let of = |start: &str, read: &str, before: &str| {
        format!(
            "(let [zero (fill (rel 10.0) 0.0)
                   still (generate (rel 10.0) (fn [p] {start}))
                   r (generate (rel 10.0) (fn [p] (+ (* 0.5 (texel (prev r {read}) p.px)) (float p.px.x))))]
               [r (generate (rel 10.0) (fn [p] {before}))])"
        )
    };
    let is_bad = "(= (mod p.px.x 7) 3)";
    let [bad, good] = ["BAD", "0.0"].map(|x| format!("(if {is_bad} {x} p.uv.y)"));
    let parts = |x: &str| format!("(vec2 {x} BAD)");
    let pairs = [
        (
            of(&bad, "still", "(texel still p.px)"),
            of(&good, "still", &bad),
        ),
        (
            of(&parts("p.uv.x"), "still.x", "(texel still.y p.px)"),
            of("p.uv.x", "still", "BAD"),
        ),
        (
            of(&parts("p.uv.x"), "still.y", "(texel still.x p.px)"),
            of("p.uv.x", "zero", "(texel still p.px)"),
        ),
    ];
    for (one, other) in &pairs {
        alike(&[(one, other)]);
    }
}

/// STATE-24, STATE-28, STATE-29, STATE-42, STATE-43, STATE-46, EVERY-02, HOLD-WHEN: what holds something for another tick
/// takes it as a cell does.
#[test]
fn an_operator_with_state_takes_what_a_cell_takes() {
    alike(&[
        (
            "(every-when (= (mod t 2) 0) (if (= t 4) BAD (float t)))",
            "(if (= t 4) BAD (every-when (= (mod t 2) 0) (if (= t 4) 2.0 (float t))))",
        ),
        (
            "(hold-when (< t 6) (if (= t 5) BAD (float t)) :init 0.0)",
            "(hold-when (< t 6) (if (= t 5) 4.0 (float t)) :init 0.0)",
        ),
        (
            "(smooth (float t) (if (= t 4) (/ 0.0 0.0) 0.05))",
            "(smooth (float t) (if (= t 4) 0.0 0.05))",
        ),
        (
            "(let [l (gather (= t 5) (for-each [n (port ear beat)] (if (= n 3) BAD (float n))))] (if (= t 3) 0.0 (sum l)))",
            "(let [l (gather (= t 5) (for-each [n (port ear beat)] (if (= n 3) 0.0 (float n))))] (if (= t 3) 0.0 (sum l)))",
        ),
    ]);
}

/// ISLAND-43, SWAP-68: without the guard a cell takes everything, and what is not finite there counts as never taken once
/// a swap brings the guard.
#[test]
fn a_swap_that_brings_the_guard_leaves_nothing_behind() {
    let island = |guard: &str, body: &str| {
        format!(
            "(defisland a :tick 60{guard} :out [(n Float :init 0.0)]
               (let [t (+ (prev t 0) 1) x {body}] (send (if (finite? x) x -1.0) -> n)))
             (port a n)"
        )
    };
    let none = " :nan-guard false";
    for bad in NOT_FINITE {
        let sums = format!("(+ (prev x 0.0) (if (< t 3) {bad} 1.0))");
        // Nothing takes the number out of the cell again.
        let stays = ticks(&island(none, &sums));
        assert_eq!(
            stays,
            ticks(&island(none, "(if (= t 0) 1.0 (/ 0.0 0.0))")),
            "{bad}"
        );
        // From the swap on it is as if the cell began there.
        let swapped = format!(
            "{}\n;; === swap 4\n{}",
            island(none, &sums),
            island("", &sums)
        );
        let begins = "(if (< t 5) (/ 0.0 0.0) (float (- t 4)))";
        assert_eq!(ticks(&swapped), ticks(&island(none, begins)), "{bad}");
    }
}

/// PORT-53 to PORT-55, STORE-32: a port for values sends what a cell would hold, a port for events nothing that is not
/// finite, and a `Save` of it does not happen.
#[test]
fn nothing_goes_out_that_is_not_finite() {
    alike(&[
        (
            "(send (if (= t 3) BAD (float t)) -> p)",
            "(if (= t 3) (nothing) (send (float t) -> p))",
        ),
        (
            "(send [(float t) (if (= t 3) BAD (float t))] -> p)",
            "(send [(float t) (if (= t 3) 2.0 (float t))] -> p)",
        ),
        (
            "(send [1.0 BAD] -> p)",
            "(if (= t 1) (send [1.0 0.0] -> p) (send [1.0 0.0] -> p))",
        ),
    ]);
    for bad in NOT_FINITE {
        let events = |value: &str, when: &str| {
            format!(
                "(defisland a :tick 60 :out [(e (Events (List Float)))]
                   (let [t (+ (prev t 0) 1)] (if {when} (send [1.0 {value}] -> e) (nothing))))
                 (port a e)"
            )
        };
        let value = format!("(if (= t 3) {bad} (float t))");
        assert_eq!(
            ticks(&events(&value, "true")),
            ticks(&events("(float t)", "(not= t 3)")),
            "{bad}"
        );
        let saves = |value: &str, when: &str| {
            format!(
                "(Stored s :type Float :else 0.5)
                 (let [t (+ (prev t 0) 1) v (stored s)] (if {when} (Save s {value}) (nothing)) v)"
            )
        };
        assert_eq!(
            ticks(&saves(&value, "true")),
            ticks(&saves("(float t)", "(not= t 3)")),
            "{bad}"
        );
    }
}

/// PORT-55, STORE-32: a message for an `OscOut` in which a number is not finite does not go to a port for events and is not
/// saved, wherever in it the number stands. What a cell keeps then is an open question (NR-254), so there is no value.
#[test]
fn a_message_is_finite_where_its_numbers_are() {
    for bad in NOT_FINITE {
        for arguments in ["X", "t X", "(vec2 X 1.0) t", "\"a\" true X"] {
            let message = |x: &str| format!("(osc \"/a\" {})", arguments.replace('X', x));
            let sent = |x: &str, when: &str| {
                ticks(&format!(
                    "(defisland a :tick 60 :out [(e (Events OscMessage))]
                       (let [t (+ (prev t 0) 1)] (if {when} (send {} -> e) (nothing))))
                     (port a e)",
                    message(x)
                ))
            };
            let saved = |x: &str, when: &str| {
                ticks(&format!(
                    "(Stored s :type OscMessage :else (osc \"/z\"))
                     (let [t (+ (prev t 0) 1) v (stored s)] (if {when} (Save s {}) (nothing)) v)",
                    message(x)
                ))
            };
            let now_and_then = format!("(if (= t 3) {bad} (float t))");
            for of in [&sent as &dyn Fn(&str, &str) -> Vec<String>, &saved] {
                assert_eq!(of(&now_and_then, "true"), of("(float t)", "(not= t 3)"));
                assert_ne!(of("(float t)", "true"), of("(float t)", "(not= t 3)"));
            }
            let kept = |x: &str| {
                let message = message(x);
                answer(&format!(
                    "(let [t (+ (prev t 0) 1) m {message}] (prev m (osc \"/z\")))"
                ))
            };
            assert!(matches!(kept("(float t)"), Outcome::Values { .. }));
            assert!(matches!(kept(&now_and_then), Outcome::Stop { .. }));
        }
    }
}

/// FINITE-19: a literal that is rounded to infinity is found where a cell with a guard begins with it, and nowhere else.
#[test]
fn an_infinite_literal_is_no_start_value() {
    let huge = format!("4{}.0", "0".repeat(38));
    let largest = format!("3{}.0", "0".repeat(38));
    let island = |guard: &str, start: &str| {
        format!(
            "(defisland a :tick 60{guard} :out [(n Float :init 0.0)] (let [x (+ (prev x {start}) 1.0)] (send x -> n)))
             (port a n)"
        )
    };
    let count = |text: &str| found("E-ZUSTAND-03", text);
    assert_eq!(count(&island("", &huge)), 1);
    assert_eq!(count(&island(" :nan-guard true", &huge)), 1);
    assert_eq!(count(&island(" :nan-guard false", &huge)), 0);
    assert_eq!(count(&island("", &largest)), 0);
    assert_eq!(count(&format!("(+ 1.0 {huge})")), 0);
    let list = |start: &str| format!("(let [l (prev l [1.0 {start}])] (count l))");
    assert_eq!((count(&list(&huge)), count(&list(&largest))), (1, 0));
}

/// GPU-05, EACH-13: a cell in the body of a `for-each` or a `generate` takes the same whichever way it is computed: the
/// kernels compute without a guard, and what they give is looked at before it is written down.
#[test]
fn a_cell_takes_the_same_in_blocks() {
    let bodies = [
        "(for-each [x (range 40)] (let [h (+ (* 0.5 (prev h 1.0)) (/ 1.0 (float (- x (* 5 t)))))] h))",
        "(for-each [x (range 40)] (let [h (+ (prev h (/ 0.0 0.0)) (float x))] h))",
        "(for-each [x (range 40)] (let [v (vec2 (float x) (/ (float t) (float (- x 9))))] (+ v (prev v (vec2 1.0 2.0)))))",
        "(for-each [x (range 40)] (smooth (if (= x t) (/ 1.0 0.0) (float t)) 0.05))",
        "(let [r (generate (rel 8.0) (fn [p] (/ 1.0 (- (float p.px.x) (float (* 3 t))))))] (+ r (prev r (generate (rel 8.0) (fn [q] 1.0)))))",
    ];
    let ways = [1, 3].map(|threads| Blocks {
        from: 1,
        threads,
        for_a_part: 0,
        rounds: 0,
        stands: threads == 1,
        samples: threads == 1,
        ahead: threads == 1,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    });
    for body in bodies {
        let text = format!("(let [t (+ (prev t 0) 1)] {body})");
        let program = Program {
            text: &text,
            size: Size::Of(4, 2),
        };
        let recording = Recording::ticks(TICKS);
        let alone = run_in_blocks(&program, &recording, Blocks::NONE);
        assert!(matches!(alone, Outcome::Values { .. }), "{text}: {alone:?}");
        for blocks in ways {
            let with = run_in_blocks(&program, &recording, blocks);
            assert_eq!(format!("{with:?}"), format!("{alone:?}"), "{text}");
        }
    }
}
