//! Where a limit of the engine stops a program (ADR-0053 sentence 5): a value of any kind counts,
//! and a program below the limit goes on. What a program gives is not stated here (AGENTS.md rule
//! 30); the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, run};

const ELEMENTS: &str = "more elements than the engine counts";
const VALUES: &str = "larger values than the engine counts";

/// The reason to stop within so many ticks, or nothing if the program goes on for that long.
fn stop(text: &str, ticks: usize) -> Option<String> {
    match run(&Program::new(text), &Recording::ticks(ticks)) {
        Outcome::Stop { reason, .. } => Some(reason),
        Outcome::Values { .. } => None,
        Outcome::Error { findings } => panic!("{text}: {findings:?}"),
    }
}

/// Records, enums and collections that hold the one before twice, so many of them in one another.
/// `made` writes the value of a level from that of the level below.
fn doubled(levels: usize, types: fn(usize) -> String, made: fn(usize) -> String) -> String {
    let types: String = (1..=levels).map(types).collect();
    let bindings: String = (1..=levels).map(made).collect();
    format!("(defrecord D0 (n Int)) {types}\n(let [d0 (D0 :n 1) {bindings}] d{levels})")
}

/// What holds a value twice is twice as large, whatever holds it.
#[test]
fn a_value_that_doubles_reaches_a_limit() {
    type Level = fn(usize) -> String;
    let ways: [(Level, Level); 3] = [
        (
            |n| format!("(defrecord D{n} (a D{0}) (b D{0})) ", n - 1),
            |n| format!("d{n} (D{n} :a d{0} :b d{0}) ", n - 1),
        ),
        (
            |n| format!("(defenum D{n} (N{n}) (C{n} D{0} D{0})) ", n - 1),
            |n| format!("d{n} (C{n} d{0} d{0}) ", n - 1),
        ),
        (
            |n| format!("(defrecord D{n} (a (List D{0})) (b (List D{0}))) ", n - 1),
            |n| format!("d{n} (D{n} :a [d{0}] :b [d{0}]) ", n - 1),
        ),
    ];
    for (types, made) in ways {
        let small = doubled(8, types, made);
        assert_eq!(stop(&small, 1), None, "{small}");
        let large = doubled(24, types, made);
        assert_eq!(stop(&large, 1).as_deref(), Some(VALUES), "{large}");
    }
}

/// `with` makes a whole record, so that a tick can make too many parts though no value is too large.
#[test]
fn a_tick_that_makes_many_parts_reaches_a_limit() {
    let fields: String = (0..200).map(|n| format!("(f{n} Int) ")).collect();
    let values: String = (0..200).map(|n| format!(":f{n} 1 ")).collect();
    for (times, reason) in [(10, None), (30_000, Some(VALUES))] {
        let text = format!(
            "(defrecord R {fields})\n(iterate (R {values}) {times} (fn [r i] (with r :f0 i)))"
        );
        assert_eq!(stop(&text, 1).as_deref(), reason, "{text}");
    }
}

/// `=` goes over all that lies in two values.
#[test]
fn a_tick_that_compares_many_parts_reaches_a_limit() {
    let text = doubled(
        12,
        |n| format!("(defenum D{n} (N{n}) (C{n} D{0} D{0})) ", n - 1),
        |n| format!("d{n} (C{n} d{0} d{0}) ", n - 1),
    );
    let text = text.replace("(defrecord D0 (n Int))", "(defenum D0 (C0 Int))");
    let text = text.replace("(D0 :n 1)", "(C0 1)");
    for (times, reason) in [(10, None), (3000, Some(VALUES))] {
        let compared = format!("(iterate true {times} (fn [b i] (= d12 d12)))");
        let text = text.replace("] d12)", &format!("] {compared})"));
        assert_eq!(stop(&text, 1).as_deref(), reason, "{text}");
    }
}

/// A type can hold itself in a collection (TYPE-11), so a value can lie deeper with every tick.
#[test]
fn a_value_that_deepens_reaches_a_limit() {
    for text in [
        "(defrecord T (of (List T)))\n(let [t (T :of [(prev t (T :of []))])] t)",
        "(defenum T (N) (C (List T)))\n(let [t (C [(prev t (N))])] t)",
    ] {
        assert_eq!(stop(text, 100), None, "{text}");
        assert_eq!(stop(text, 700).as_deref(), Some(VALUES), "{text}");
    }
}

/// Lanes share what a value holds, but in the value of `main` it is written out for each.
#[test]
fn what_lanes_share_counts_for_each_in_the_value() {
    let text = format!("\"{}\"", "a".repeat(1000));
    let raster = "(generate (rel 1.0) (fn [p] p.px.x))";
    for (types, value) in [
        ("", "(range 1000)"),
        ("", "(pool Int :capacity 1000 :domain :cpu)"),
        (
            "",
            "(append (pool Int :capacity 1000 :domain :cpu) (range 1000))",
        ),
        ("", &text),
        ("", "[(range 500) (range 500)]"),
        ("(defrecord R (xs (List Int)))", "(R :xs (range 1000))"),
        ("(defenum E (A (List Int)) (B))", "(A (range 1000))"),
        ("", raster),
    ] {
        let many =
            |lanes: usize| format!("{types}\n(let [v {value}] (for-each [x (range {lanes})] v))");
        for (lanes, reason) in [(2, None), (40_000, Some(ELEMENTS))] {
            let text = many(lanes);
            let program = Program {
                text: &text,
                size: fugator::Size::Of(40, 25),
            };
            let reached = match run(&program, &Recording::ticks(1)) {
                Outcome::Stop { reason, .. } => Some(reason),
                Outcome::Values { .. } => None,
                Outcome::Error { findings } => panic!("{text}: {findings:?}"),
            };
            assert_eq!(reached.as_deref(), reason, "{text}");
        }
    }
}

/// What an island sends and what a `Save` writes counts only as long as some island can still read it:
/// a run goes on for any time, but one with an island that has no tick for long does not.
#[test]
fn what_no_tick_reads_again_does_not_count() {
    const KEPT: &str = "more messages than the engine keeps";
    let sends =
        "(defisland a :tick 60 :out [(e (Events Int))] (for-each [i (range 20000)] (send i -> e)))";
    let saves = "(Stored x :type Int :else 0)
        (defisland a :tick 60 (for-each [i (range 20000)] (Save x i)))";
    for (writes, reads) in [(sends, "(count (port a e))"), (saves, "(stored x)")] {
        assert_eq!(stop(&format!("{writes}\n{reads}"), 60), None, "{writes}");
        let slow = format!("{writes}\n(defisland b :tick 1 1)\n{reads}");
        assert_eq!(stop(&slow, 3), None, "{slow}");
        assert_eq!(stop(&slow, 60).as_deref(), Some(KEPT), "{slow}");
    }
}
