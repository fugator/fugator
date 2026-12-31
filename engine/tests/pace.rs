//! Relations between a run and the same run on another computer (`68-lag`, AGENTS.md rule 30): one that stands still for a
//! while, or whose screen shows more or fewer pictures. What a tick gives is not stated here; the comparison with the model
//! judges that.

use fugator::{Outcome, Program, Recording, Value, run};

/// So many ticks each run has.
const TICKS: usize = 40;

/// The value of each tick of `main` in a block with its script.
fn given(block: &str) -> Vec<Value> {
    given_for(block, TICKS)
}

fn given_for(block: &str, ticks: usize) -> Vec<Value> {
    match run(&Program::new(block), &Recording::of_block(block, ticks)) {
        Outcome::Values { ticks, .. } => ticks.into_iter().map(|of| of.value.unwrap()).collect(),
        other => panic!("{block}: {other:?}"),
    }
}

/// The two parts of each value: of a run whose ticks say when they lie, and what they give.
fn by_time(block: &str) -> Vec<[Value; 2]> {
    let parts = |value| match value {
        Value::Record { fields, .. } => {
            let parts: Vec<Value> = fields.into_iter().map(|(_, value)| value).collect();
            <[Value; 2]>::try_from(parts).expect("two parts")
        }
        other => panic!("{block}: {other:?}"),
    };
    given(block).into_iter().map(parts).collect()
}

/// What the language counts itself, each as a number, and so many ticks behind a gap it stands where it would be without one:
/// a state goes only one step in a tick, one that is asked how long it has held is asked behind that, and a delay gives what
/// was there before the gap for as long as it is.
const COUNTS: [(&str, usize); 10] = [
    ("(round-int (* 60.0 (seconds (time-true true))))", 0),
    ("(round-int (* 60.0 (seconds (since-enter))))", 0),
    (
        "(sequence (stay 0 :for 0.12) (stay 1 :for 0.14) (stay 2))",
        3,
    ),
    (
        "(match (states (A) ((A) (to (B) :after 0.1)) ((B) (to (A) :after 0.12))) ((A) 1) ((B) 2))",
        3,
    ),
    ("(round-int (* 60.0 (seconds (playhead m))))", 0),
    ("(round-int (* 60.0 (seconds (time-scaled 2.0))))", 0),
    ("(round-int (* 60.0 (seconds (state-time z))))", 3),
    ("(if (pulse-rate 7.0) 1 0)", 1),
    ("(round-int (* 60.0 (seconds (delay now 0.1))))", 7),
    ("(round-int (* 1000000.0 (random)))", 0),
];

fn counting(count: &str) -> String {
    format!(
        "(defenum Z (A) (B)) (defrecord P (at Int) (is Int)) (Timeline m (Loop 0:00.1 0:00.25)) \
         (let [z (states (A) ((A) (to (B) :after 0.13)) ((B) (to (A) :after 0.09)))] \
           (P :at (round-int (* 60.0 (seconds now))) :is {count}))"
    )
}

/// The number that stands there.
fn number(value: &Value) -> i32 {
    match value {
        Value::Int(number) => *number,
        other => panic!("{other:?}"),
    }
}

/// LAG-13 to LAG-18, RAND-03: whatever the language counts itself stands after a standstill where it stood at that time without one.
#[test]
fn a_standstill_takes_no_time_away() {
    for (count, behind) in COUNTS {
        let program = counting(count);
        let without = by_time(&program);
        for (at, lasts) in [(3, "0.05"), (8, "0.1"), (8, "0.017"), (13, "0.2")] {
            let with = by_time(&format!("{program}\n;; @ {at} :stands {lasts}"));
            let is_a_gap = |of: &[[Value; 2]]| number(&of[1][0]) - number(&of[0][0]) > 1;
            let gap = with
                .windows(2)
                .position(is_a_gap)
                .expect("ticks are left out");
            // One run goes on for longer than the other one.
            let last = number(&without[TICKS - 1][0]);
            let both = |of: &&[Value; 2]| number(&of[0]) <= last;
            for of in with[gap + 1 + behind..].iter().take_while(both) {
                assert!(without.contains(of), "{count}: {lasts} from {at}: {of:?}");
            }
        }
    }
}

/// When each tick of `main` lies, how often the island has computed by then, and how long it plays.
fn island(head: &str, script: &str, ticks: usize) -> Vec<[i32; 3]> {
    let block = format!(
        "(defisland a :tick 120 {head} :out [(n Int :init 0) (t Int :init 0)] \
           (let [c (+ (prev c 0) 1)] (send c -> n) \
             (send (round-int (* 120.0 (seconds (time-true true)))) -> t))) \
         [(round-int (* 60.0 (seconds now))) (port a n) (port a t)]{script}"
    );
    let three = |value: Value| match value {
        Value::List(three) => [0, 1, 2].map(|k| number(&three[k])),
        other => panic!("{other:?}"),
    };
    given_for(&block, ticks).into_iter().map(three).collect()
}

/// LAG-02, LAG-03, LAG-05: an island that catches up computes every tick, one that does not leaves out those that were due, and
/// both stand at the same time.
#[test]
fn an_island_catches_up_as_far_as_its_head_says() {
    let without = island("", "", 2 * TICKS);
    let counts = [
        ":on-overrun :skip",
        ":max-catchup 0",
        "",
        ":max-catchup 0.2",
        ":max-catchup 0.5",
    ]
    .map(|head| {
        let [now, count, time] = *island(head, "\n;; @ 9 :stands 0.3", TICKS).last().unwrap();
        let [_, all, there] = *without.iter().find(|of| of[0] == now).unwrap();
        assert_eq!(time, there, "{head}");
        assert_eq!(count == all, head == ":max-catchup 0.5", "{head}");
        count
    });
    let [skips, none, some, more, all] = counts;
    assert!(
        skips <= none && none < some && some < more && more < all,
        "{counts:?}"
    );
}

/// A program that shows a picture and says when each of its ticks lies, and how long it is.
fn shown(rate: &str, script: &str) -> Vec<Value> {
    given(&format!(
        "(Venue F (Output w :display 1 {rate})) \
         (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))) \
         [(seconds now) (seconds tick-dt)]{script}"
    ))
}

/// LAG-21 to LAG-25: a rate that stands in the text holds on every screen, but where that shows nearly a multiple of it, each
/// tick belongs to a picture; without it the screen says it, and without a screen there are as many as ever.
#[test]
fn a_screen_says_when_main_computes() {
    let screen = |shows: &str| format!("\n;; @ 0 w :shows {shows}");
    assert_eq!(shown("", &screen("0")), shown("", ""));
    assert_eq!(shown(":rate 60", ""), shown("", ""));
    for rate in ["24", "30", "50", "62.5", "144"] {
        let written = shown(&format!(":rate {rate}"), "");
        assert_eq!(shown("", &screen(rate)), written, "{rate}");
        for screen in ["0", rate, "77.7"].map(screen) {
            assert_eq!(
                shown(&format!(":rate {rate}"), &screen),
                written,
                "{rate}{screen}"
            );
        }
    }
    let of_a_screen = shown("", &screen("59.94"));
    assert_eq!(shown(":rate 60", &screen("59.94")), of_a_screen);
    let with_zeros = format!("59.94{}", "0".repeat(60));
    assert_eq!(shown("", &screen(&with_zeros)), of_a_screen);
    let when = |values: &[Value]| -> Vec<Value> {
        let first = |value: &Value| match value {
            Value::List(of) => of[0].clone(),
            other => panic!("{other:?}"),
        };
        values.iter().map(first).collect()
    };
    let every_second = shown(":rate 30", &screen("59.94"));
    let (all, half) = (when(&of_a_screen), when(&every_second));
    assert!(all.iter().step_by(2).zip(&half).all(|(a, b)| a == b));
}

/// LAG-26: a screen that changes its rate changes nothing about the ticks before, and from then on they lie as far apart as on
/// the other one.
#[test]
fn a_screen_can_change() {
    let of = |values: Vec<Value>, k: usize| -> Vec<Value> {
        let part = |value: Value| match value {
            Value::List(of) => of[k].clone(),
            other => panic!("{other:?}"),
        };
        values.into_iter().map(part).collect()
    };
    for (one, other) in [("60", "144"), ("50", "59.94"), ("144", "24")] {
        let lines = format!("\n;; @ 0 w :shows {one}\n;; @ 12 w :shows {other}");
        let before = shown("", &format!("\n;; @ 0 w :shows {one}"));
        let alone = shown("", &format!("\n;; @ 0 w :shows {other}"));
        let both = shown("", &lines);
        let same = both.iter().zip(&before).take_while(|(a, b)| a == b).count();
        assert!(0 < same && same < TICKS, "{one} {other}");
        assert_eq!(of(both, 1)[same..], of(alone, 1)[same..], "{one} {other}");
    }
}

/// LAG-08, LAG-26: nobody knows of a change before it comes: which of the ticks a standstill leaves out does not depend on it.
#[test]
fn a_change_to_come_leaves_no_tick_out() {
    let lines = |to: &str| format!("\n;; @ 0 w :shows 30\n;; @ 2 :stands 0.0625\n;; @ 10 {to}");
    let (alone, before) = (shown("", ""), shown("", &lines("w :shows 30")));
    assert_ne!(alone[..2], before[..2]);
    for to in ["w :shows 120", "w :shows 1000", "w :shows 7"] {
        let both = shown("", &lines(to));
        assert_eq!(both[..2], before[..2], "{to}");
        assert_ne!(both[2..], before[2..], "{to}");
    }
}

/// So many times a second an island computes that says when its last tick lay.
const RATES: [&str; 6] = ["120", "20", "10", "7", ":display", "120 :max-catchup 0.0"];

/// A version of that program.
fn last(rate: &str) -> String {
    format!(
        "(defisland a :tick {rate} :out [(n Int :init 0)] (send (round-int (* 1000.0 (seconds now))) -> n))\n\
         [(round-int (* 1000.0 (seconds now))) (port a n)]"
    )
}

/// LAG-02, LAG-08, LAG-12: whatever versions come in a gap, behind it the last tick of the island is the last one that was
/// due, the same as on a computer that has not stood still.
#[test]
fn a_swap_in_a_gap_leaves_the_last_tick_due() {
    let ticks = 14;
    for (from, next) in RATES.iter().flat_map(|from| RATES.map(|to| (from, to))) {
        for (k, swaps) in [
            format!("\n;; === swap 2\n{}", last(next)),
            format!("\n;; === swap 4\n{}", last(next)),
            format!(
                "\n;; === swap 3\n{}\n;; === swap 4\n{}",
                last("2"),
                last(next)
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let block = |script: &str| format!("{}{script}{swaps}", last(from));
            let there = given_for(&block(""), ticks);
            for stands in ["0.0375", "0.05", "0.0542", "0.1"] {
                let behind = given_for(&block(&format!("\n;; @ 2 a :stands {stands}")), ticks);
                assert_eq!(behind[10..], there[10..], "{from} {next} {k} {stands}");
            }
        }
    }
}

/// LAG-12: a swap to the same program changes nothing in a gap either, nor do two of them.
#[test]
fn a_swap_to_the_same_program_changes_nothing_in_a_gap() {
    for head in [
        "",
        ":max-catchup 0.0",
        ":max-catchup 0.02",
        ":on-overrun :skip",
    ] {
        for rate in ["120", "50", "20", "7"] {
            let program = format!(
                "(defisland a :tick {rate} {head} :out [(n Int :init 0) (t Int :init 0)] \
                   (let [c (+ (prev c 0) 1)] (send c -> n) (sequence (wait 0.02) (send c -> t)))) \
                 (let [c (+ (prev c 0) 1)] [c (port a n) (port a t)])"
            );
            for stands in [
                "\n;; @ 2 a :stands 0.0375",
                "\n;; @ 1 :stands 0.1",
                "\n;; @ 0 :stands 0.02",
            ] {
                let alone = given_for(&format!("{program}{stands}"), 14);
                for at in 1..8 {
                    let one = format!("{program}{stands}\n;; === swap {at}\n{program}");
                    let two = format!("{one}\n;; === swap {}\n{program}", at + 1);
                    assert_eq!(given_for(&one, 14), alone, "{one}");
                    assert_eq!(given_for(&two, 14), alone, "{two}");
                }
            }
        }
    }
}

/// LAG-10, LAG-34, ISLAND-07: an island that computes for a while holds up no other one, and what it gives is there once it is
/// done: `main` computes each of its ticks, and reads at each what it reads without that, or something from before.
#[test]
fn a_tick_that_takes_long_holds_up_no_other_island() {
    let without = island("", "", TICKS);
    let same = island("", "\n;; @ 4 a :takes 0.008\n;; @ 9 a :takes 0.0083", TICKS);
    assert_eq!(
        without, same,
        "each is done before the next tick of `main` begins"
    );
    for (head, takes) in [("", "0.03"), (":max-catchup 0", "0.05"), ("", "0.2")] {
        let lines = [4, 5, 20].map(|k| format!("\n;; @ {k} a :takes {takes}"));
        let with = island(head, &lines.concat(), TICKS);
        assert_ne!(without, with);
        let mut waits = 0;
        for ([now, _, there], [then, _, at]) in without.iter().zip(&with) {
            assert_eq!(now, then, "`main` keeps its beat");
            assert!(at <= there, "{head} {takes}");
            waits += usize::from(at < there);
        }
        assert!(waits > 0 && with.last().unwrap()[2] == without.last().unwrap()[2]);
    }
}

/// LAG-08, LAG-34: where `main` computes for a while, the picture stands for so long as where it stands still behind that tick.
#[test]
fn main_stands_while_it_computes() {
    for takes in ["0.05", "0.1", "0.3"] {
        let [takes, stands] = [("takes", 0), ("stands", 1)]
            .map(|(word, k)| island("", &format!("\n;; @ {k} main :{word} {takes}"), TICKS));
        // A standstill can only begin with a tick of `show`, half a period later.
        let ticks = |of: &[[i32; 3]]| of.iter().map(|of| of[0]).collect::<Vec<_>>();
        let (takes, stands) = (ticks(&takes), ticks(&stands));
        assert!(takes[1] > 1 && takes[0] == 0 && stands[0] == 0);
        assert!((takes[1] - stands[1]).abs() <= 1 && takes[2] == takes[1] + 1);
    }
}

/// LAG-27, LAG-28, LAG-34: a line that names no island, no output for pictures, or no such number says nothing.
#[test]
fn a_line_on_the_computer_is_written_in_one_way() {
    let program = "(Venue F (Output w :display 1)) (defisland a :tick 30 :out [(n Int :init 0)] (send 1 -> n)) \
                   (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))) (port a n)";
    let outcome = |line: &str| {
        let block = format!("{program}\n;; @ 2 {line}");
        run(&Program::new(&block), &Recording::of_block(&block, 9))
    };
    let right = [
        ":stands 0.5",
        "a :stands 1",
        "main :stands 0.1",
        "show :stands 0.1",
        "w :shows 50",
        "w :shows 0",
        "a :takes 0.02",
        "main :takes 1",
    ];
    for line in right {
        assert!(matches!(outcome(line), Outcome::Values { .. }), "{line}");
    }
    let wrong = [
        ":stands",
        ":stands 0",
        ":stands -1",
        ":stands (+ 1 1)",
        ":stands 1 2",
        ":stands x",
        "b :stands 1",
        "w :stands 1",
        "a :shows 50",
        ":shows 50",
        "w :shows",
        "w :shows -50",
        "w :shows 50 60",
        "v :shows 50",
        ":takes 0.02",
        "show :takes 0.02",
        "b :takes 0.02",
        "w :takes 0.02",
        "a :takes",
        "a :takes 0",
        "a :takes -1",
        "a :takes 0.02 0.02",
    ];
    // Nobody waits for the ticks behind that.
    for line in [
        ":stands 40000000",
        "main :stands 1e12",
        "a :stands 200000000000000000",
        ":stands 100000000000000000000000000",
        "a :takes 40000000",
        "main :takes 100000000000000000000000000",
    ] {
        assert!(matches!(outcome(line), Outcome::Stop { .. }), "{line}");
    }
    for line in wrong {
        assert!(matches!(outcome(line), Outcome::Stop { .. }), "{line}");
    }
}
