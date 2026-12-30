//! Islands over two swaps, one soon after the other, that change how often they compute and in which blocks. What is on its
//! way then comes to a tick after them, and what has come does not come again. What a program gives is not stated here
//! (AGENTS.md rule 30): what the one island counts is held against what the other one has sent.

use fugator::{Outcome, Program, Recording, Value, run};

/// How often the sender and the reader compute, and the `:offset` of the reader, for which it needs a block.
type Clocks<'c> = [&'c str; 3];

/// An island that numbers its events, and one that counts those it reads and adds up their numbers.
fn version([sender, reader, offset]: Clocks<'_>) -> String {
    format!(
        "(defisland a :tick {sender} :out [(e (Events Int))] (let [c (+ (prev c 0) 1)] (send c -> e)))
(defisland b :tick {reader} :in [(e (Events Int) :from a {offset})]
  :out [(count Int :init 0) (sum Int :init 0) (first Int :init 0) (last Int :init 0)]
  (let [read (+ (prev read 0) (count e)) total (+ (prev total 0) (sum e))
        one (if (= 0 (prev read 0)) (or-else (first e) 0) (prev one 0))
        end (max (prev end 0) (or-else (last e) 0))]
    (do (send read -> count) (send total -> sum) (send one -> first) (send end -> last))))
[(port b count) (port b sum) (port b first) (port b last)]"
    )
}

/// ISLAND-05, ISLAND-33, SWAP-02: each event comes to one tick of the reader, whichever version it was sent in and
/// whichever reads it.
#[test]
fn each_event_comes_once_over_two_swaps() {
    let of = |sender, reader| [sender, reader, ""];
    let with = |sender, reader, offset| [sender, reader, offset];
    let programs: [[Clocks<'_>; 3]; 5] = [
        [of("480 :block 64", "7"), of("240", "60"), of("30", "30")],
        [
            of("4800 :block 640", "7"),
            of("60", "480 :block 4"),
            of("480", "240"),
        ],
        [
            of("960 :block 32", "480"),
            of("480 :block 4", "960 :block 7"),
            of("60", "30"),
        ],
        [
            with("480 :block 40", "480 :block 2", ":offset 16"),
            with("480", "960 :block 7", ":offset 3"),
            with("480 :block 2", "480 :block 8", ""),
        ],
        [
            with("60", "480 :block 16", ":offset 16"),
            with("480", "30", ""),
            with("480", "480 :block 8", ":offset 1"),
        ],
    ];
    for versions in programs {
        for swaps in [[2, 3], [3, 4], [3, 6]] {
            let [first, then, last] = versions.map(version);
            let [one, other] = swaps;
            let text = format!("{first}\n;; === swap {one}\n{then}\n;; === swap {other}\n{last}");
            let outcome = run(&Program::new(&text), &Recording::ticks(24));
            let Outcome::Values { ticks, .. } = &outcome else {
                panic!("{text}: {outcome:?}");
            };
            let Some(Value::List(of)) = ticks.last().and_then(|of| of.value.as_ref()) else {
                panic!("{text}: {outcome:?}");
            };
            let of = of.iter().map(|of| match of {
                Value::Int(of) => i64::from(*of),
                of => panic!("{of:?}"),
            });
            let [count, sum, first, last] = of.collect::<Vec<i64>>()[..] else {
                panic!("four numbers");
            };
            assert!(count > 5, "{count} events in\n{text}");
            assert_eq!(count, last - first + 1, "{text}");
            assert_eq!(2 * sum, count * (first + last), "{text}");
        }
    }
}
