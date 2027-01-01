//! Relations between ways to write to a port and to read it (AGENTS.md rule 30). What a program
//! reads is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// An island that sends to the value port `n` and the events `e` in some of its ticks.
const SENDER: &str = "(defisland a :tick 90 :out [(n Int :init 4) (e (Events Int))]
  (let [c (+ (prev c 0) 1)]
    (when (= (mod c 2) 0) (do (send c -> n) (send (* c c) -> n) (send c -> e)))))";

const CLOCKS: &[&str] = &["7", "45", "60", "90", "240"];

/// PORT-20: an input in the head reads what `port` reads with the same marks.
#[test]
fn an_input_reads_what_port_reads() {
    for clock in CLOCKS {
        for (entry, port, use_of) in [
            ("(n Int :from a)", "(port a n)", "(+ X 1)"),
            ("(n Int :from a :init 9)", "(port a n :init 9)", "(+ X 1)"),
            (
                "(n Int :from a :read :latest)",
                "(port a n :read :latest)",
                "X",
            ),
            (
                "(n Int :from a :read :all)",
                "(port a n :read :all)",
                "(count X)",
            ),
            ("(e (Events Int) :from a)", "(port a e)", "(count X)"),
        ] {
            let name = &entry[1..2];
            let with = |head: &str, read: &str| {
                let sent = use_of.replace('X', read);
                ticks(&format!(
                    "{SENDER} (defisland b :tick {clock} {head} :out [(m Int :init 0)] \
                     (send {sent} -> m)) (port b m)"
                ))
            };
            assert_eq!(
                with(&format!(":in [{entry}]"), name),
                with("", port),
                "{clock} {entry}"
            );
        }
    }
}

/// PORT-12: of several messages of one tick `:latest` reads the last.
#[test]
fn the_last_message_of_a_tick_counts() {
    let program = |sends: &str| {
        ticks(&format!(
            "(defisland a :tick 60 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] {sends})) \
             (port a n)"
        ))
    };
    let one = program("(send c -> n)");
    assert_eq!(program("(send 7 -> n) (send c -> n)"), one);
    assert_eq!(
        program("(send (+ c 1) -> n) (send 7 -> n) (send c -> n)"),
        one
    );
}

/// PORT-06, PORT-09: a start value counts until the first message, and that of the reader comes
/// before that of the port.
#[test]
fn the_start_value_of_the_reader_counts() {
    let program = |port: &str, reader: &str| {
        ticks(&format!(
            "(defisland a :tick 7 :out [(n Int {port})] (send 1 -> n)) (port a n {reader})"
        ))
    };
    let of_the_port = program(":init 5", "");
    assert_eq!(program(":init 8", ":init 5"), of_the_port);
    assert_eq!(program("", ":init 5"), of_the_port);
    assert_eq!(program(":init 5", ":init 5"), of_the_port);
}

/// PORT-03, PORT-05: `:all` reads a value port as events: one for each message.
#[test]
fn all_reads_as_events() {
    for clock in CLOCKS {
        let program = |output: &str, read: &str| {
            ticks(&format!(
                "(defisland a :tick {clock} :out [(n {output})] \
                   (let [c (+ (prev c 0) 1)] \
                     (send 1 -> n) (when (= (mod c 2) 0) (send c -> n)))) \
                 (count (port a n {read}))"
            ))
        };
        assert_eq!(
            program("Int :init 0", ":read :all"),
            program("(Events Int)", ""),
            "{clock}"
        );
    }
}

/// PORT-14: a name that something binds hides no target.
#[test]
fn a_bound_name_hides_no_target() {
    let program = |body: &str| {
        ticks(&format!(
            "(defisland a :tick 60 :out [(n Int :init 0)] {body}) (send (port a n) -> q)"
        ))
    };
    let plain = program("(send 3 -> n)");
    assert_eq!(program("(let [n 3] (send n -> n))"), plain);
    assert_eq!(program("(let [n 1] (send 3 -> n))"), plain);
}

/// PORT-04: a port that got no message reads what it read before, so reading it in two places of
/// a tick gives one value.
#[test]
fn two_readers_of_one_tick_agree() {
    for read in ["(port a n)", "(port a n :read :latest)"] {
        let same = ticks(&format!("{SENDER} (= {read} (port a n))"));
        assert_eq!(same, ticks("true"), "{read}");
    }
}

/// PORT-03, PORT-04, ISLAND-06: `:all` reads the messages in the order they were sent, so the last
/// of them is what `:latest` reads.
#[test]
fn the_last_of_all_is_the_latest() {
    for clock in ["7", "45", "60", "90", "240"] {
        let island = format!(
            "(defisland a :tick {clock} :out [(n Int :init 0)] \
               (let [c (+ (prev c 0) 2)] (send c -> n) (send (+ c 1) -> n)))"
        );
        let all = ticks(&format!("{island} (port a n :read :all)"));
        let latest = ticks(&format!("{island} (port a n)"));
        let mut read = 0;
        for (all, latest) in all.iter().zip(&latest) {
            let Some(Value::Events(all)) = &all.value else {
                panic!("{clock}: {all:?}")
            };
            if let Some(last) = all.values.last() {
                assert_eq!(Some(last), latest.value.as_ref(), "{clock}");
                read += 1;
            }
        }
        assert!(read > 0, "{clock}");
    }
}

/// PORT-31, DEFOP-03: a reader in an operator is one of its own at each call, so the call is as if
/// the reader stood there.
#[test]
fn a_reader_in_an_operator_has_its_own_start() {
    let program = |first: &str, second: &str| {
        ticks(&format!(
            "(defisland a :tick 30 :out [(n Int)] (send 1 -> n)) \
             (defop r [(d Int)] -> Int (port a n :init d)) (+ {first} (* 10 {second}))"
        ))
    };
    let written = program("(port a n :init 5)", "(port a n :init 6)");
    assert_eq!(program("(r 5)", "(r 6)"), written);
    assert_eq!(program("(r 5)", "(port a n :init 6)"), written);
}

/// PORT-17: a value with parts goes through a port whole, so it reads as if each part had gone through a
/// port of its own; and PORT-03, PORT-05: `:all` reads of it what a port of events carries.
#[test]
fn a_value_with_parts_goes_through_whole() {
    for (of, whole) in [
        ("P", "(P :x X :ys YS)"),
        ("E", "(B X YS)"),
        ("(List Int)", "[X (count YS) 3]"),
        ("(List (List Int))", "[YS [X] []]"),
        ("(List P)", "[(P :x 1 :ys YS) (P :x X :ys [])]"),
    ] {
        let with = |x: &str, ys: &str| whole.replace("YS", ys).replace('X', x);
        let (start, sent) = (with("7", "[7]"), with("c", "[c 1]"));
        let read = |main: &str| {
            ticks(&format!(
                "(defrecord P (x Int) (ys (List Int)))
(defenum E (A) (B Int (List Int)))
(defisland a :tick 60 :out [(x Int :init 7) (ys (List Int) :init [7])
                            (w {of} :init {start}) (e (Events {of}))]
  (let [c (+ (prev c 0) 1)]
    (when (= (mod c 2) 0)
      (do (send c -> x) (send [c 1] -> ys) (send {sent} -> w) (send {sent} -> e)))))
{main}"
            ))
        };
        // Alone on the top level a form with a capital head would be a declaration (TICK-05).
        let parts = format!("(do {})", with("(port a x)", "(port a ys)"));
        assert_eq!(read("(port a w)"), read(&parts), "{whole}");
        assert_eq!(
            read("(for-each [w (port a w :read :all)] w)"),
            read("(for-each [w (port a e)] w)"),
            "{whole}"
        );
    }
}

/// ADR-0053 sentence 5: a run keeps many small messages, and stops before large ones fill the memory.
#[test]
fn large_messages_have_a_limit() {
    let answer = |length: usize| {
        let text = format!(
            "(defisland a :tick 480 :out [(o (List Int) :init [])] (send (range {length}) -> o))
(count (port a o))"
        );
        run(&Program::new(&text), &Recording::ticks(3))
    };
    assert!(matches!(answer(1000), Outcome::Values { .. }));
    let Outcome::Stop { reason, .. } = answer(600_000) else {
        panic!("eight of them come in a tick of main");
    };
    assert_eq!(reason, "more messages than the engine keeps");
}

/// NUM-08, PORT-43: two outputs that read each other through two `prev` hold numbers of one type, whichever says which. The
/// engine says so of both, or stops where no start value says it, and ends no run.
#[test]
fn outputs_in_a_circle_end_no_run() {
    let circle = |first: &str, second: &str| {
        format!(
            "(let [d (prev d (port main e :init {first})) c (prev c (port main a :init {second}))]\n  \
             (send d -> a)\n  (send c -> e)\n  (+ 0.5 d))"
        )
    };
    let sent = |of: &Tick| of.effects.iter().map(|of| of.value.clone()).collect();
    for (first, second) in [("0", "0"), ("0", "0.0"), ("0.0", "0"), ("0.0", "0.0")] {
        let text = circle(first, second);
        match run(&Program::new(&text), &Recording::ticks(TICKS)) {
            Outcome::Values { ticks, .. } => {
                let sent: Vec<Vec<Value>> = ticks.iter().map(sent).collect();
                let is_one = |of: &Value| matches!(of, Value::Float(_));
                assert!(sent.iter().flatten().all(is_one), "{text}: {sent:?}");
            }
            Outcome::Stop { reason, .. } => {
                assert_eq!((first, second), ("0", "0"));
                assert_eq!(reason, "fault of the model");
            }
            other => panic!("{text}: {other:?}"),
        }
    }
}
