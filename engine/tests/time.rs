//! Relations between times (AGENTS.md rule 30). What the time is is not stated here; the comparison
//! with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn holds(text: &str) {
    for tick in ticks(text) {
        assert_eq!(tick.value, Some(Value::Bool(true)), "{text}");
    }
}

fn floats(text: &str) -> Vec<f32> {
    let float = |tick: Tick| match tick.value {
        Some(Value::Float(x)) => x,
        other => panic!("{text}: {other:?}"),
    };
    ticks(text).into_iter().map(float).collect()
}

/// Spans, some of them no longer than nothing.
const SPANS: &[&str] = &[
    "(seconds 1)",
    "(seconds 0.25)",
    "(seconds 0.1)",
    "(seconds 0)",
    "(seconds -2.5)",
    "tick-dt",
];

/// TIME-05, TIME-07: `+` and `-` undo each other, also where a time runs round.
#[test]
fn adding_and_taking_away_undo_each_other() {
    for a in SPANS {
        holds(&format!("(= (- (+ now {a}) {a}) now)"));
        holds(&format!("(= (- (+ now {a}) now) {a})"));
        holds(&format!("(= (- (- {a})) {a})"));
        for b in SPANS {
            holds(&format!("(= (+ {a} {b}) (+ {b} {a}))"));
            holds(&format!("(= (- {a} {b}) (+ {a} (- {b})))"));
        }
    }
}

/// TIME-06: of two spans exactly one of smaller, equal and larger holds, and adding the time of
/// the tick to both changes nothing about it.
#[test]
fn times_have_an_order() {
    for a in SPANS {
        for b in SPANS {
            let count = |x: &str, y: &str| {
                format!("(+ (+ (if (< {x} {y}) 1 0) (if (= {x} {y}) 1 0)) (if (< {y} {x}) 1 0))")
            };
            holds(&format!("(= {} 1)", count(a, b)));
            holds(&format!("(= (< {a} {b}) (< (+ now {a}) (+ now {b})))"));
        }
    }
}

/// TIME-03, TIME-04, ISLAND-27: `tick-dt` is what `now` has gone on since the last tick.
#[test]
fn time_goes_on_by_tick_dt() {
    holds("(let [t now] (= t (+ (prev t (- now tick-dt)) tick-dt)))");
}

/// ISLAND-30, TIME-10: `tick-rate` is one over the seconds of `tick-dt`.
#[test]
fn the_rate_is_one_over_the_span() {
    let product = floats("(* tick-rate (seconds tick-dt))");
    for x in product {
        assert!((x - 1.0).abs() <= f32::EPSILON, "{x}");
    }
}

/// IF-02, ISLAND-30: where only some elements ask for the rate, they get the one that all get.
#[test]
fn some_elements_ask_for_the_rate() {
    for ask in ["(if (< x 1) tick-rate 0.0)", "(if (< x 1) 0.0 tick-rate)"] {
        let all = ask.replace("tick-rate", "rate");
        holds(&format!(
            "(let [rate tick-rate] (all (for-each [x (range 3)] (= {ask} {all}))))"
        ));
    }
}

/// TIME-09, TIME-10, TIME-11: a number of seconds that a span can hold comes back from it.
#[test]
fn seconds_come_back() {
    for x in ["0.0", "1.0", "0.5", "0.25", "-3.75", "100.0"] {
        holds(&format!("(= (seconds (seconds {x})) {x})"));
    }
}

/// TIME-12, TIME-13: a `cycle` stays from 0 to below 1, comes back after its span, and is 0 where
/// the span is no longer than nothing.
#[test]
fn a_cycle_stays_in_its_bounds() {
    for span in [
        "(seconds 1)",
        "(seconds 0.25)",
        "(seconds 0)",
        "(seconds -2.5)",
    ] {
        let zero = floats(&format!("(if (< (seconds 0) {span}) 1.0 0.0)"));
        for t in ["now", "(+ now (seconds 0.3))", "(- now (seconds 7.1))"] {
            for (x, open) in floats(&format!("(cycle {t} {span})")).iter().zip(&zero) {
                assert!((0.0..1.0).contains(x), "{t} {span}: {x}");
                assert!(*open == 1.0 || *x == 0.0, "{t} {span}: {x}");
            }
            holds(&format!(
                "(= (cycle (+ {t} {span}) {span}) (cycle {t} {span}))"
            ));
        }
    }
}

/// TIME-03: `now` is the time of the island in which it stands.
#[test]
fn each_island_has_its_own_time() {
    for clock in ["50", "60", "120"] {
        let island = |sent: &str| {
            ticks(&format!(
                "(defisland a :tick {clock} :out [(n Int :init 0)] \
                   (let [c (+ (prev c -1) 1) s (+ (prev s -1.0) 1.0)] (send {sent} -> n))) (port a n)"
            ))
        };
        let zero = format!("(if (= (seconds now) (/ s {clock}.0)) c -9)");
        assert_eq!(island(&zero), island("c"), "{clock}");
    }
}
