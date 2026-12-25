//! Relations between programs with islands (AGENTS.md rule 30). What an island gives is not stated
//! here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Bodies of an island with the outputs `n`, an `Int`, and `e`, events with an `Int`.
const BODIES: &[&str] = &[
    "(send 3 -> n)",
    "(let [c (+ (prev c 0) 1)] (send c -> n) (when (= (mod c 3) 0) (send c -> e)))",
    "(send 1 -> n) (send (if (entered?) 7 8) -> n) (send 1 -> e) (send 2 -> e)",
    "(every 4 (do (send 5 -> n) (send 6 -> e)))",
    "(when (= (port a n) 0) (do (send (count (port a e)) -> n) (send 9 -> e)))",
];

/// Clocks slower than, as fast as and faster than that of `main`.
const CLOCKS: &[&str] = &["7", "30", "50", "60", "90", "120", "240", ":display"];

/// An island `a` and an expression of `main` that reads all it sends.
fn island(clock: &str, body: &str) -> String {
    format!("(defisland a :tick {clock} :out [(n Int :init 0) (e (Events Int))] {body})")
}

const READS: &str = "(+ (* 100 (port a n)) (count (port a e)))";

/// ISLAND-23: without a screen `:display` is the clock with 60 ticks a second.
#[test]
fn the_clock_of_a_screen_is_sixty() {
    for body in BODIES {
        assert_eq!(
            ticks(&format!("{} {READS}", island(":display", body))),
            ticks(&format!("{} {READS}", island("60", body))),
            "{body}"
        );
    }
}

/// ISLAND-27, ISLAND-40: `:max-dt` bounds what `tick-dt` says, and one that no tick reaches is as good as any other; what
/// reads neither `tick-dt` nor `tick-rate`, gives the same with any.
#[test]
fn a_longest_step_bounds_the_time_of_a_tick_alone() {
    let clocks = [("5", 0.2), ("60", 1.0 / 60.0), ("240", 1.0 / 240.0)];
    for (clock, period) in clocks {
        for longest in ["0.0625", "1", "50"] {
            let with = format!("{clock} :max-dt {longest}");
            for body in BODIES {
                assert_eq!(
                    ticks(&format!("{} {READS}", island(&with, body))),
                    ticks(&format!("{} {READS}", island(clock, body))),
                    "{body} {with}"
                );
            }
            let body = "(let [r (int tick-rate)] (send r -> n))";
            let free = format!("{clock} :max-dt 50");
            let [bound, free] =
                [&with, &free].map(|clock| ticks(&format!("{} {READS}", island(clock, body))));
            let is_longer = period > longest.parse::<f64>().expect("a number");
            assert_eq!(bound != free, is_longer, "{with}");
        }
    }
}

/// ISLAND-21: a block of n samples at f is the clock f/n.
#[test]
fn a_clock_can_be_written_as_blocks() {
    for body in BODIES {
        for (blocks, clock) in [
            ("(block 1 :of 90)", "90"),
            ("(block 2 :of 240)", "120"),
            ("(block 256 :of 7680)", "30"),
        ] {
            assert_eq!(
                ticks(&format!("{} {READS}", island(blocks, body))),
                ticks(&format!("{} {READS}", island(clock, body))),
                "{body} {blocks}"
            );
        }
    }
}

/// ISLAND-22: an island with blocks of one sample is one without, as far as it reads no events
/// (ISLAND-33 lets them wait a block).
#[test]
fn blocks_of_one_sample_are_none() {
    for clock in ["50", "60", "120"] {
        for body in BODIES.iter().filter(|body| !body.contains("port a e")) {
            assert_eq!(
                ticks(&format!(
                    "{} {READS}",
                    island(&format!("{clock} :block 1"), body)
                )),
                ticks(&format!("{} {READS}", island(clock, body))),
                "{body} {clock}"
            );
        }
    }
}

/// ISLAND-04, ISLAND-25: where an island stands in the text says nothing.
#[test]
fn the_order_of_definitions_says_nothing() {
    let other = "(defisland b :tick 40 :in [(n Int :from a)] :out [(m Int :init 1)] (send n -> m))";
    let main = "(+ (port a n) (* 10 (port b m)))";
    for body in BODIES {
        for clock in CLOCKS {
            let a = island(clock, body);
            let first = ticks(&format!("{a} {other} {main}"));
            for text in [
                format!("{other} {a} {main}"),
                format!("{main} {other} {a}"),
                format!("{other} {main} {a}"),
            ] {
                assert_eq!(ticks(&text), first, "{text}");
            }
        }
    }
}

/// ISLAND-19: an island nobody reads changes nothing for the others.
#[test]
fn an_island_nobody_reads_changes_nothing() {
    for body in BODIES {
        for clock in CLOCKS {
            let a = format!("{} {READS}", island(clock, body));
            let with = format!("(defisland z :tick 240 :out [(n Int :init 5)] (send 6 -> n)) {a}");
            assert_eq!(ticks(&with), ticks(&a), "{body} {clock}");
        }
    }
}

/// ISLAND-08: the name of an island that sends alone says nothing.
#[test]
fn the_name_of_a_lone_island_says_nothing() {
    for body in BODIES {
        let text = format!("{} {READS}", island("90", body));
        let named = text
            .replace("defisland a", "defisland zz")
            .replace("port a", "port zz");
        assert_eq!(ticks(&text), ticks(&named), "{body}");
    }
}

/// ISLAND-02, ISLAND-07, PORT-16: what an island sends to itself it reads in its next tick, as it
/// would its own `prev`.
#[test]
fn an_island_reads_itself_one_tick_later() {
    for clock in CLOCKS {
        for step in ["1", "-3", "(if (entered?) 5 2)"] {
            let read = format!("(send (+ (port a n) {step}) -> n)");
            let held = format!("(let [c (+ (prev c 0) {step})] (send c -> n))");
            assert_eq!(
                ticks(&format!("{} (port a n)", island(clock, &read))),
                ticks(&format!("{} (port a n)", island(clock, &held))),
                "{clock} {step}"
            );
        }
    }
}

/// ISLAND-03, ISLAND-26: a tick reads only what was sent before it, so the first tick of `main`
/// reads the start value of a port, and a second island on the way makes nothing earlier.
#[test]
fn nothing_is_read_before_it_was_sent() {
    for clock in CLOCKS {
        let a = island(clock, "(send 1 -> n)");
        let near = ticks(&format!("{a} (= (port a n) 0)"));
        assert_eq!(near[0], ticks("true")[0], "{clock}");
        let b =
            "(defisland b :tick 240 :in [(n Int :from a)] :out [(n Int :init 0)] (send n -> n))";
        let far = ticks(&format!("{a} {b} (= (port b n) 0)"));
        let waits = |ticks: &[Tick]| ticks.iter().filter(|t| **t == near[0]).count();
        assert!(waits(&far) >= waits(&near), "{clock}");
    }
}

/// ISLAND-02, ISLAND-03: an island reads what its twin with the same clock sends one tick later,
/// never in the tick that begins with it, also where the ticks do not lie evenly.
#[test]
fn a_twin_is_read_one_tick_later() {
    for clock in CLOCKS.iter().chain(&["11", "13", "165", "59"]) {
        let program = |sent: &str| {
            let count = "(let [c (+ (prev c 0) 1)]";
            ticks(&format!(
                "(defisland a :tick {clock} :out [(n Int :init 0)] {count} (send c -> n))) \
                 (defisland b :tick {clock} :in [(n Int :from a)] :out [(m Int :init 0)] \
                   {count} (send {sent} -> m))) \
                 (port b m)"
            ))
        };
        assert_eq!(program("n"), program("(- c 1)"), "{clock}");
    }
}

/// ISLAND-22, ISLAND-32: the samples of a block are computed when it begins, so a reader with
/// smaller blocks gets them no later than from an island that computes sample by sample, and some
/// of them sooner.
#[test]
fn a_block_leaves_when_it_begins() {
    let read = |block: &str| -> Vec<i32> {
        let text = format!(
            "(defisland a :tick 480 :block {block} :out [(n Int :init 0)] \
               (let [c (+ (prev c 0) 1)] (send c -> n))) \
             (defisland b :tick 480 :block 4 :in [(n Int :from a)] :out [(m Int :init 0)] \
               (send n -> m)) \
             (port b m)"
        );
        let int = |tick: Tick| match tick.value {
            Some(Value::Int(n)) => n,
            other => panic!("{text}: {other:?}"),
        };
        ticks(&text).into_iter().map(int).collect()
    };
    let (blocks, samples) = (read("10"), read("1"));
    assert!(blocks.iter().zip(&samples).all(|(a, b)| a >= b));
    assert_ne!(blocks, samples);
}
