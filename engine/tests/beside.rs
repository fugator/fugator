//! Where the engine stops as it cannot do what the rules leave open yet, and where not: beside what runs at the same time.
//! What a program gives is not stated here (AGENTS.md rule 30): it is held against the same program written in another way.

use fugator::{Outcome, Program, Recording, Size, Value, run};

/// What the ticks give, and why the engine stops.
fn outcome(text: &str, ticks: usize) -> (Vec<Option<Value>>, Option<String>) {
    let size = Size::Of(2, 1);
    match run(&Program { text, size }, &Recording::ticks(ticks)) {
        Outcome::Values { ticks, .. } => (ticks.into_iter().map(|of| of.value).collect(), None),
        Outcome::Stop { reason, .. } => (Vec::new(), Some(reason)),
        Outcome::Error { findings } => panic!("{text}: {findings:?}"),
    }
}

/// FADE-39: a branch of an `xfade` has its effect as one of a `match` as long as it runs alone. Beside another one the
/// engine stops, wherever the effect goes and whichever of the two has it; without an effect it goes on.
#[test]
fn a_branch_acts_only_while_it_runs_alone() {
    let island = "(defisland welle :tick 60 :out [(n Int :init 0)] BODY)\n(port welle n)";
    let program = |form: &str, [first, then]: [&str; 2]| {
        let body = format!(
            "(let [n (+ (prev n 0) 1) s (if (< n 4) (Hell) (Dunkel))]\n  \
               ({form} ((Hell) {first}) ((Dunkel) {then})))"
        );
        format!(
            "(defenum Look (Hell) (Dunkel))\n{}",
            island.replace("BODY", &body)
        )
    };
    let (send, none) = ("(do (send n -> n) 1.0)", "3.0");
    for effects in [[send, none], [none, send], [send, send]] {
        let faded = program("xfade s :time 0.05", effects);
        let matched = program("match s", effects);
        for ticks in 1..=3 {
            let (values, stops) = outcome(&faded, ticks);
            assert_eq!(stops, None, "{faded}");
            assert_eq!(values, outcome(&matched, ticks).0, "{faded}");
        }
        assert!(outcome(&faded, 6).1.is_some(), "{faded}");
        assert_eq!(outcome(&matched, 6).1, None, "{matched}");
    }
    assert_eq!(
        outcome(&program("xfade s :time 0.05", [none, none]), 6).1,
        None
    );
}

/// SRC-03, SRC-04, PORT-42: a port of a pen gives events of the type `PenEvent`, which the checker knows. So an input takes
/// them from a pen, and from another device that gives other events under the same name as little as any other type.
#[test]
fn an_input_reads_the_events_of_a_pen_from_a_pen() {
    let program = |device: &str, of: &str| {
        format!(
            "{device}\n(defisland a :tick 60 :in [(pen (Events {of}) :from o)] :out [(n Int :init 0)]
  (send (count pen) -> n))\n(port a n)"
        )
    };
    let (values, stops) = outcome(&program("(Pen o)", "PenEvent"), 2);
    assert_eq!((values.len(), stops), (2, None));
    let findings = |of: &str| {
        let text = program("(OscIn o :port 9000 :out [(pen (Events Float))])", of);
        let size = Size::Of(2, 1);
        match run(&Program { text: &text, size }, &Recording::ticks(2)) {
            Outcome::Error { findings } => findings,
            other => panic!("{text}: {other:?}"),
        }
    };
    assert_eq!(findings("PenEvent"), findings("Int"));
}

/// A tick computes a binding that nobody reads where the model does, as of a call of an operator with an `(entered?)` in
/// a body with a bit of its own (#377). So it stops at the limit of the elements as with one that is read, and
/// it does not where no `(entered?)` stands there (INCR-01).
#[test]
fn a_binding_nobody_reads_stops_as_one_that_is_read() {
    let program = |body: &str, read: &str| {
        format!(
            "(defop f [(x Int)] -> Int (reset-when false {body}))
(let [a (f (count (range 100000000)))] {read})"
        )
    };
    let stops = |body: &str, read: &str| outcome(&program(body, read), 1).1;
    let (with, without) = ("(if (entered?) x 1)", "(if (< x 1) x 1)");
    assert!(stops(with, "a").is_some());
    assert_eq!(stops(with, "1"), stops(with, "a"));
    assert_eq!(stops(without, "a"), stops(with, "a"));
    assert_eq!(stops(without, "1"), None);
}

/// ZS-25: the events of an island that a swap takes away wait for it. Where a later swap brings it back with events of
/// another type, the model does not see that, and the engine stops; with events of the same type it goes on.
#[test]
fn an_island_that_comes_back_has_events_of_its_type() {
    let reader = |of: &str, from: &str| {
        format!(
            "(defisland b :tick 60 {from} :out [(n Int :init 0)]
  (let [n (+ (prev n 0) {of})] (send n -> n)))\n(port b n)"
        )
    };
    let version = |of: &str, event: &str| {
        let from = format!(":in [(e (Events {of}) :from a)]");
        format!(
            "(defisland a :tick 60 :out [(e (Events {of}))] (send {event} -> e))\n{}",
            reader("(count e)", &from)
        )
    };
    let events = [("Int", "1"), ("Float", "1.0"), ("Bool", "true")];
    for (before, event) in events {
        for (after, other) in events {
            let text = format!(
                "{}\n;; === swap 2\n{}\n;; === swap 4\n{}",
                version(before, event),
                reader("1", ""),
                version(after, other)
            );
            let (values, stops) = outcome(&text, 7);
            assert_eq!(stops.is_none(), before == after, "{text}: {stops:?}");
            assert_eq!(values.len(), if before == after { 7 } else { 0 });
        }
    }
}
