//! `fugator::play`: a program that changes while it plays (`69-swap`). What a program gives is not
//! stated here (AGENTS.md rule 30): what it gives while versions come in is held against the rehearsal
//! of a block with the same versions (ADR-0076), and that is for the model to judge.

use std::io::{BufRead, BufReader, Read, Write};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use fugator::command::{CONFIRM, Changed, END, ENDED, LOSS, Performance, Told, in_short, perform};
use fugator::files::{
    ANOTHER_TEXT, NOTHING_IN_IT, Record, Rewritten, Watched, as_recorded, files_of, put_all_back,
};
use fugator::media::Played;
use fugator::play::{Change, Host, Incoming, New, VERSIONS, play, script_line, swap_line};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Tick, run};

/// What became of a version, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Came {
    Swapped(u64),
    Loses,
    Wrong,
    Kept(String),
}

/// For a test that waits for something: it does not come for ever.
const LONG: usize = 60 * 60;

/// How many ticks of `show` a run still has behind its last version where they go on beside it.
const BEHIND: u64 = 8;

/// A host without a clock.
#[derive(Default)]
struct Stage {
    /// The versions that are there from a tick of `show` on.
    versions: Vec<(u64, New)>,
    /// The lines that come in with a tick of `show`.
    lines: Vec<(u64, &'static str)>,
    /// How many ticks of `show` there are.
    ends: u64,
    /// The tick of `show` that is computed.
    now: u64,
    ticks: Vec<Tick>,
    came: Vec<(Came, Vec<Finding>)>,
    /// What was said to each line, and of how many versions something was told by then.
    judged: Vec<(usize, Result<(), &'static str>)>,
    /// Whether the ticks go on while a version is read; then the last ones are so many behind the last version.
    is_beside: bool,
    /// The ticks of `show` behind which a version was given.
    asked: Vec<u64>,
    /// When each tick of `main` begins, and when the next one does.
    lie: Vec<[Duration; 2]>,
    /// What an output for sound got with each.
    heard: Vec<Played>,
    /// The lines on how long a tick has computed beside the others, each with its tick of `show`, and of how many versions
    /// something was told by then.
    took: Vec<(usize, u64, String)>,
}

impl Host for Stage {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        if self.is_beside {
            // It is no use to compute thousands of them meanwhile.
            std::thread::sleep(Duration::from_micros(50));
            if !self.versions.is_empty() || self.came.len() < self.asked.len() {
                self.ends = k + BEHIND;
            }
        }
        let now = self.lines.iter().filter(|(of, _)| *of == k);
        let line = |line: &str| Incoming::Line(line.to_string());
        (k < self.ends).then(|| now.map(|of| line(of.1)).collect())
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, judged: Result<(), &'static str>) {
        self.judged.push((self.came.len(), judged));
    }

    fn lies(&mut self, at: Duration, next: Duration) {
        self.lie.push([at, next]);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn sounds(&mut self, _: &str, tick: Played) {
        self.heard.push(tick);
    }

    fn changes(&mut self) -> Option<New> {
        let now = self.now;
        let next = self.versions.pop_if(|(from, _)| *from <= now)?;
        // One at a time is on its way.
        assert_eq!(self.asked.len(), self.came.len());
        self.asked.push(now);
        Some(next.1)
    }

    fn goes_on_beside(&self) -> bool {
        self.is_beside
    }

    fn took(&mut self, k: u64, line: &str) {
        let line = script_line(k, line).unwrap();
        // Of one that takes long somebody hears later than of those behind it, and a script has its lines in their order.
        self.took.push((self.came.len(), k, line));
        self.took.sort_by_key(|&(version, k, _)| (version, k));
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        let came = match change {
            Change::Swapped { after } => Came::Swapped(after),
            Change::Loses => Came::Loses,
            Change::Wrong => Came::Wrong,
            Change::Kept { reason, .. } => Came::Kept(reason.to_string()),
        };
        self.came.push((came, findings.to_vec()));
    }
}

/// Another version, and before which tick of `main` it is to play.
type Later<'t> = (u64, &'t str, bool);

/// Plays a program for so many ticks of `main`, while versions and lines come in.
fn played(
    text: &str,
    later: &[Later<'_>],
    lines: &[(u64, &'static str)],
    ticks: usize,
) -> (Stage, Outcome) {
    // Each is there from the last tick of `show` before on, so that no line comes in between.
    let later: Vec<Later<'_>> = later
        .iter()
        .map(|&(k, text, of)| (2 * k - 1, text, of))
        .collect();
    played_from(text, &later, lines, ticks)
}

/// The same, where each version is there from its tick of `show` on.
fn played_from(
    text: &str,
    later: &[Later<'_>],
    lines: &[(u64, &'static str)],
    ticks: usize,
) -> (Stage, Outcome) {
    let versions = later.iter().rev().map(|&(from, text, confirm)| {
        let text = text.to_string();
        (from, New { text, confirm })
    });
    let mut stage = Stage {
        versions: versions.collect(),
        lines: lines.to_vec(),
        ends: 2 * ticks as u64,
        ..Stage::default()
    };
    let outcome = play(&Program::new(text), None, &mut stage);
    (stage, outcome)
}

fn block(text: &str, later: &[Later<'_>]) -> String {
    let later = later
        .iter()
        .map(|&(before, text, confirm)| format!("\n{}\n{text}", swap_line(before, confirm)));
    text.to_string() + &later.collect::<String>()
}

fn rehearsed(text: &str, ticks: usize) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::of_block(text, ticks)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Programs with a change of each: a value, a new cell, another order, other white space, a cell that
/// goes, an island that comes, one that reads what was sent, a record, and what is stored.
const EDITS: &[[&str; 2]] = &[
    [
        "(let [n (+ (prev n 0) 1)] n)",
        "(let [n (+ (prev n 0) 3)] n)",
    ],
    [
        "(let [n (+ (prev n 0) 1)] n)",
        "; another\n(let [m (+ (prev m 5) 1)\n      n (+ (prev n 0) 1)]\n  (* m n))",
    ],
    [
        "(let [a (+ (prev a 0) 1) b (+ (prev b 5) a)] (* a b))",
        "(let [a (+ (prev a 0) 1)] a)",
    ],
    [
        "(let [t (+ (prev t 0) 1) xs (if (= (mod t 3) 0) [1 2] [2 3])]\n\
         \x20 (for-each [x xs :key x] (let [n (+ (prev n 0) x)] n)))",
        "(let [t (+ (prev t 0) 1) xs (if (= (mod t 3) 0) [1 2] [2 3 4])]\n\
         \x20 (for-each [x xs :key x] (let [n (+ (prev n 0) x)] (* 2 n))))",
    ],
    [
        "(defisland a :tick 90 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] (send c -> n)))\n\
         (port a n)",
        "(defisland a :tick 90 :out [(n Int :init 0)] (let [c (+ (prev c 0) 2)] (send c -> n)))\n\
         (defisland b :tick 7 :out [(m Int :init 0)]\n\
         \x20 (let [s (+ (prev s 0) (port a n))] (send s -> m)))\n\
         (+ (port b m) (* 1000 (port a n)))",
    ],
    [
        "(defrecord P (x Int) (y Int))\n(Stored s :type P :else (P :x 0 :y 0))\n\
         (let [n (+ (prev n 0) 3) p (stored s)] (Save s (P :x n :y (+ p.y 1))) p.x)",
        "(defrecord P (x Int) (y Int))\n(Stored s :type P :else (P :x 0 :y 0))\n\
         (let [n (+ (prev n 0) 3) p (stored s)] (Save s (P :x n :y (+ p.y 1))) p.y)",
    ],
];

/// SWAP-01, SWAP-03, SWAP-13, SWAP-14: whenever a version comes in, the run is that of the block with a
/// swap there, and one that loses something needs a word for it here, too.
#[test]
fn a_version_goes_on_as_in_a_block() {
    let (mut swapped, mut lost) = (0, 0);
    for [one, other] in EDITS {
        // Back again, too, and with and without a word that confirms a loss.
        for [from, to] in [[one, other], [other, one]] {
            for k in [1, 4, 75] {
                for confirm in [false, true] {
                    let later = [(k, *to, confirm), (k + 3, *from, true)];
                    let whole = block(from, &later);
                    let outcome = run(&Program::new(&whole), &Recording::ticks(80));
                    let (stage, played) = played(from, &later, &[], 80);
                    assert!(matches!(played, Outcome::Values { .. }), "{whole}");
                    assert_eq!(stage.ticks.len(), 80, "{whole}");
                    assert_eq!(stage.came.len(), 2, "{whole}");
                    match outcome {
                        Outcome::Values { ticks, .. } => assert_eq!(stage.ticks, ticks, "{whole}"),
                        // Then the version that cannot be taken is refused.
                        Outcome::Stop { reason, .. } => {
                            assert!(
                                stage
                                    .came
                                    .iter()
                                    .any(|(of, _)| *of == Came::Kept(reason.clone()))
                            );
                            continue;
                        }
                        Outcome::Error { .. } => panic!("{whole}"),
                    }
                    match &stage.came[0].0 {
                        Came::Swapped(after) => {
                            assert_eq!(*after, k, "{whole}");
                            swapped += 1;
                        }
                        Came::Loses => {
                            assert!(!confirm, "{whole}");
                            lost += 1;
                        }
                        other => panic!("{whole}: {other:?}"),
                    }
                }
            }
        }
    }
    assert!(swapped > 0 && lost > 0, "{swapped} {lost}");
}

/// Plays a program that does not wait for its versions, which are there from the fifth tick of `main` on.
fn played_beside(text: &str, later: &[&str]) -> Stage {
    let later = later.iter().rev().map(|text| {
        let text = text.to_string();
        let confirm = true;
        (9, New { text, confirm })
    });
    let mut stage = Stage {
        versions: later.collect(),
        is_beside: true,
        ..Stage::default()
    };
    let outcome = play(&Program::new(text), None, &mut stage);
    assert!(matches!(outcome, Outcome::Values { .. }), "{text}");
    stage
}

/// SWAP-01, SWAP-03: the ticks can go on while a version is read and checked. Then it takes its place a little later, and
/// the run is that of the block with a swap there. A tick of `main` with which a version was tried has computed for longer
/// than the others wait, and a line says so (LAG-29).
#[test]
fn the_ticks_go_on_beside_a_version() {
    // It takes a while to read so many.
    let many = |k: usize| format!("\n(defop f{k} [(x Float)] -> Float (* x (sin (+ x 0.5))))");
    let many: String = (0..200).map(many).collect();
    let mut meanwhile = 0;
    for [one, other] in EDITS {
        for [from, to] in [[one, other], [other, one]] {
            let to = format!("{to}{many}");
            let begun = Instant::now();
            let stage = loop {
                let stage = played_beside(from, &[&to, from]);
                // That an island takes long which only a later version has no recording can say yet (#1272).
                let is_told = |(_, _, line): &(usize, u64, String)| {
                    let name = line.split(' ').nth(3).unwrap();
                    name == "main" || from.contains(&format!("(defisland {name} "))
                };
                if stage.took.iter().all(is_told) {
                    break stage;
                }
                assert!(
                    begun.elapsed() < Duration::from_secs(120),
                    "{:?}",
                    stage.took
                );
            };
            let ticks = stage.ticks.len();
            let [(Came::Swapped(first), _), (second, _)] = &stage.came[..] else {
                panic!("{from}: {:?}", stage.came);
            };
            meanwhile += 2 * first - stage.asked[0];
            // Of a version that has not come something was told, too, and the one before it goes on.
            let is_of = |of: &&(usize, u64, String), version| match second {
                Came::Kept(_) => of.0.min(1) == version,
                _ => of.0 == version,
            };
            let with_lines = |text: &str, version: usize| {
                let lines = stage.took.iter().filter(|of| is_of(of, version));
                lines.fold(text.to_string(), |all, (_, _, line)| all + "\n" + line)
            };
            let [before, to, again] =
                [with_lines(from, 0), with_lines(&to, 1), with_lines(from, 2)];
            let mut later = vec![(*first, to.as_str(), true)];
            match second {
                Came::Swapped(second) => later.push((*second, again.as_str(), true)),
                Came::Kept(why) => {
                    // The block stops for that, too.
                    let whole = block(from, &[later[0], (first + 1, from, true)]);
                    let outcome = run(&Program::new(&whole), &Recording::ticks(ticks));
                    let is_so =
                        |of: &Outcome| matches!(of, Outcome::Stop { reason, .. } if reason == why);
                    assert!(is_so(&outcome), "{whole}: {why}");
                }
                other => panic!("{from}: {other:?}"),
            }
            let whole = block(&before, &later);
            assert_eq!(stage.ticks, rehearsed(&whole, ticks), "{whole}");
        }
    }
    assert!(meanwhile > EDITS.len() as u64 * 2, "{meanwhile}");
}

/// SWAP-01: a version that is not taken changes nothing either where the ticks do not wait for it.
#[test]
fn a_version_that_is_not_taken_ends_no_tick() {
    let text = "(let [n (+ (prev n 0) 1)] n)";
    let wrong = ["(", "(+ 1 true)", "(Pen)", "1\n;; === swap 2\n2"];
    let stage = played_beside(text, &wrong);
    assert_eq!(stage.came.len(), wrong.len());
    let is_taken = |(came, _): &(Came, _)| matches!(came, Came::Swapped(_));
    assert!(!stage.came.iter().any(is_taken), "{:?}", stage.came);
    assert_eq!(stage.ticks, rehearsed(text, stage.ticks.len()));
}

/// SWAP-01: what has an error, what the engine lacks, from the beginning or only in the first tick, what
/// is a block of versions itself and what would lose something changes nothing.
#[test]
fn a_version_that_is_not_taken_changes_nothing() {
    let text = "(Control k :default 0.5)\n(let [n (+ (prev n 0) 1)] (+ (float n) (control k)))";
    let lines = [(3, "k 0.25"), (9, "k 1.0")];
    let plain = played(text, &[], &lines, 10).0.ticks;
    let wrong = ["(", "(+ 1 true)", "(let [n (+ (prev n 0) 1)] (+ n true))"];
    let lacks = [
        "(Pen)",
        "(let [n (+ (prev n 0) 1)] (count (range (if (< 0 n) 2000000000 n))))",
    ];
    let kept = |of: &Came| matches!(of, Came::Kept(_));
    let versions = wrong.map(|of| (of, Came::Wrong)).into_iter();
    let versions = versions.chain([
        ("1\n;; === swap 2\n2", Came::Kept(VERSIONS.to_string())),
        ("7", Came::Loses),
    ]);
    let versions: Vec<_> = versions.map(|(text, came)| (text, Some(came))).collect();
    for (other, came) in versions.into_iter().chain(lacks.map(|of| (of, None))) {
        for k in [1, 2, 5] {
            // One that comes behind it has its turn, and is the same as the one that plays.
            let later = [(k, other, false), (k + 1, text, false)];
            let (stage, outcome) = played(text, &later, &lines, 10);
            assert!(matches!(outcome, Outcome::Values { .. }), "{other}");
            assert!(stage.judged.iter().all(|(_, judged)| judged.is_ok()));
            assert_eq!(stage.ticks, plain, "{other}");
            let [(first, findings), (second, _)] = &stage.came[..] else {
                panic!("{other}: {:?}", stage.came);
            };
            assert!(
                came.as_ref().map_or(kept(first), |of| of == first),
                "{other}: {first:?}"
            );
            assert_eq!(
                *first == Came::Wrong,
                findings.iter().any(Finding::is_error),
                "{other}"
            );
            assert_eq!(*second, Came::Swapped(k + 1), "{other}");
        }
    }
}

/// SRC-16, SRC-24, ZS-26: a fader stays where it was moved to over a swap that keeps its Control, and one that the
/// new version brings, or that no one has touched, stands on what that version says.
#[test]
fn a_fader_stays_where_it_was_moved_to() {
    let text = "(Control a :default 0.5)\n(Control b :default 0.5)\n[(control a) (control b)]";
    let lines = [(1, "a 0.25"), (12, "b 1.0")];
    let plain = played(text, &[], &lines, 12).0.ticks;
    let same = format!("; again\n{text}");
    let (stage, _) = played(text, &[(2, &same, false), (5, text, false)], &lines, 12);
    assert_eq!(stage.ticks, plain);

    // One with `:slew` goes on from what `show` sent last (SRC-24).
    let slow = text.replace("0.5)", "0.5 :slew 0.05)");
    let ticks = played(&slow, &[], &lines, 12).0.ticks;
    assert_ne!(ticks, plain);
    let same = format!("; again\n{slow}");
    let (stage, _) = played(&slow, &[(2, &same, false), (5, &slow, false)], &lines, 12);
    assert_eq!(stage.ticks, ticks);

    // The default of a fader that was moved plays no part, and that of another one does.
    let other = text.replace("0.5", "0.75");
    let (stage, _) = played(text, &[(3, &other, false)], &lines[..1], 12);
    assert_eq!(stage.came.len(), 1);
    let moved = played(&other, &[], &lines[..1], 12).0.ticks;
    assert_eq!(stage.ticks[..3], plain[..3]);
    // What `show` sends in the tick of the swap is there one tick later (ISLAND-03).
    assert_eq!(stage.ticks[4..], moved[4..]);

    // Where the new Control has another type, the old program plays on.
    let whole =
        "(Control a :default 5)\n(Control b :default 0.5)\n[(float (control a)) (control b)]";
    let (stage, _) = played(text, &[(3, whole, true)], &lines, 12);
    assert_eq!(stage.came[0].0, Came::Kept("shapes".to_string()));
    assert_eq!(stage.ticks, plain);
}

/// What comes in with the first tick of a version is for that version, and what comes in while it waits
/// for that tick is for the one before.
#[test]
fn a_line_is_for_the_version_that_plays() {
    let one = "(Control a :default 1)\n(control a)";
    let two = "(Control a :default 1)\n(Control b :default 1)\n(+ (control a) (* 10 (control b)))";
    let lines = [(9, "b 2"), (10, "b 3"), (10, "a 4")];
    let (whole, _) = played(two, &[], &lines[1..], 10);
    for from in [8, 9] {
        let (stage, _) = played_from(one, &[(from, two, false)], &lines, 10);
        assert_eq!(stage.came[0].0, Came::Swapped(5));
        let judged = stage.judged.iter().map(|(came, of)| (*came, of.is_ok()));
        let expected = [(0, false), (1, true), (1, true)];
        assert!(judged.eq(expected), "{:?}", stage.judged);
        assert_eq!(stage.ticks[6..], whole.ticks[6..]);
    }
}

/// A program whose `main` computes so many ticks a second, and says when each of them lies.
fn at_a_rate(rate: &str, more: &str) -> String {
    format!(
        "(Venue F (Output w :display 1 :rate {rate}))\n(Control k :default 1)\n\
         (defisland a :tick 90 :out [(n Int :init 0)] (let [c (+ (prev c 0) (control k))] (send c -> n)))\n\
         (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n\
         (let [n (+ (prev n 0) (control k)) t (time-true true)]\n\
         \x20 [(round-int (* 10000.0 (seconds now))) (round-int (* 10000.0 (seconds t))) (+ {more} (port a n))])"
    )
}

/// SWAP-01, LAG-12, LAG-22: `main` has the rate that its first output says, also while it plays. A version comes in before the
/// next tick of `main`, wherever that lies between two of `show`: the run is that of the block. What came before that tick is
/// for the version that played, so with one that gives the same the run is as if none had come.
#[test]
fn a_version_comes_in_at_any_rate() {
    let lines = [(5, "k 3"), (11, "k 7"), (12, "k 2"), (31, "k 5")];
    for (one, other) in [
        ("50", "50"),
        ("59.94", "24"),
        ("24", "144"),
        ("7.3", "7.3"),
        ("100", "33.3"),
    ] {
        let (one, other) = (at_a_rate(one, "n"), at_a_rate(other, "(* n 1000)"));
        let (whole, _) = played(&one, &[], &lines, 40);
        for from in [0, 3, 4, 5, 10, 11, 12, 17] {
            let (stage, _) = played_from(&one, &[(from, &other, true)], &[], 40);
            let [(Came::Swapped(first), _)] = stage.came[..] else {
                panic!("{one}: {:?}", stage.came);
            };
            let block = block(&one, &[(first, &other, true)]);
            assert!(stage.ticks.len() > 4 && first < 20, "{block}");
            assert_eq!(
                stage.ticks,
                rehearsed(&block, stage.ticks.len()),
                "{from}: {block}"
            );
            let same = one.clone() + "\n; the same";
            let (stage, _) = played_from(&one, &[(from, &same, true)], &lines, 40);
            assert_eq!(stage.came[0].0, Came::Swapped(first));
            assert!(stage.judged.iter().all(|(_, of)| of.is_ok()));
            assert_eq!(stage.ticks, whole.ticks, "{from}: {one}");
        }
    }
}

/// LAG-26, FILE-23: a tick of `main` and what is heard with it last until the next one begins, also behind a version with
/// another rate.
#[test]
fn a_tick_lasts_until_the_next_one() {
    let sounds = |rate: &str, more: &str| {
        format!(
            "(Venue F (Output w :display 1 :rate {rate}))\n(Sound gong :file \"gong.wav\" :loop true)\n\
             (AudioOut boxen :device \"x\")\n\
             (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n(output boxen (audio gong))\n{more}"
        )
    };
    for (one, other) in [("60", "60"), ("10", "60"), ("60", "10"), ("100", "23.976")] {
        let later = [(20, &*sounds(other, "2"), true)];
        let lines = [(0, "gong (Sound :duration 5.0)")];
        let (stage, _) = played_from(&sounds(one, "1"), &later, &lines, 40);
        assert!(matches!(stage.came[0].0, Came::Swapped(_)));
        assert_eq!(stage.lie.len(), stage.ticks.len());
        assert!(stage.heard.len() > 5);
        // Only with the last tick before the change nobody knows of it.
        let breaks = |of: usize| assert!(of <= usize::from(one != other), "{one} {other}: {of}");
        breaks(
            stage
                .lie
                .windows(2)
                .filter(|of| of[0][1] != of[1][0])
                .count(),
        );
        let ends = |of: &Played| of.at + of.lasts;
        breaks(
            stage
                .heard
                .windows(2)
                .filter(|of| ends(&of[0]) != of[1].at)
                .count(),
        );
    }
}

/// LAG-27, LAG-28: what a script says of the computer nobody tells the program that plays.
#[test]
fn a_line_on_the_computer_does_not_come_in() {
    let lines = [
        (2, ":stands 0.5"),
        (2, "main :stands 0.5"),
        (2, "w :shows 144"),
    ];
    let text = at_a_rate("50", "n");
    let (stage, _) = played(&text, &[], &lines, 9);
    assert!(stage.judged.len() == 3 && stage.judged.iter().all(|(_, of)| of.is_err()));
    assert_eq!(stage.ticks, played(&text, &[], &[], 9).0.ticks);
}

/// Something is written, and taken away again: the run goes on as if nothing had been, whatever was
/// written, as often as one likes (ZS-26, STORE-28).
#[test]
fn what_is_taken_back_leaves_nothing_behind() {
    let text = "(Control k :default 2)\n\
                (let [n (+ (prev n 0) (control k)) m (+ (prev m 0) n)] (+ n m))";
    let plain = played(text, &[], &[(1, "k 3")], 40).0.ticks;
    let more = text.replace("(+ n m)", "(let [t (+ (prev t 0) 1)] (+ t (+ n m)))");
    let other = text.replace("(prev m 0)", "(prev m 7)");
    let later: Vec<Later<'_>> = (1..19)
        .map(|k| (2 * k, [text, &more, text, &other][k as usize % 4], true))
        .collect();
    let (stage, _) = played(text, &later, &[(1, "k 3")], 40);
    assert!(
        stage
            .came
            .iter()
            .all(|(came, _)| matches!(came, Came::Swapped(_)))
    );
    assert_eq!(stage.came.len(), later.len());
    assert_eq!(stage.ticks[36..], plain[36..]);
}

/// A program that plays drops messages that none of its islands reads any more. A version that could
/// read one of them does not take its place, and one that reads those of the last second does.
#[test]
fn a_version_reads_no_message_that_was_dropped() {
    let sends = "(defisland a :tick 60 :out [(e (Events Int))]\n\
                 \x20 (let [c (+ (prev c 0) 1)] (send c -> e)))\n";
    let klang = |offset: &str| {
        format!(
            "{sends}(defisland b :tick 4800 :block 48 :out [(n Int :init 0)]\n\
             \x20 (let [s (+ (prev s 0) (count (port a e{offset})))] (send s -> n)))\n(port b n)"
        )
    };
    let (near, far) = (klang(" :offset 4320"), klang(" :offset 48000"));
    let slow = format!(
        "{sends}(defisland b :tick 1 :out [(n Int :init 0)]\n\
         \x20 (let [s (+ (prev s 0) (count (port a e)))] (send s -> n)))\n(port b n)"
    );
    let first = format!("{sends}(count (port a e))");
    let then = format!("{sends}(* 2 (count (port a e)))");
    for (other, is_taken) in [(&near, true), (&slow, true), (&far, false)] {
        for k in [400, 419, 421] {
            // Also where others came between.
            let between = [(k - 3, then.as_str(), true), (k - 1, first.as_str(), true)];
            for before in [&between[..0], &between] {
                let mut later = before.to_vec();
                later.push((k, other.as_str(), true));
                let (stage, outcome) = played(&first, &later, &[], 520);
                assert!(matches!(outcome, Outcome::Values { .. }));
                let last = &stage.came.last().expect("something is told of it").0;
                match is_taken {
                    true => assert_eq!(*last, Came::Swapped(k), "{other}"),
                    false => {
                        let reason = "messages that the engine has dropped";
                        assert_eq!(*last, Came::Kept(reason.to_string()), "{other}");
                        later.pop();
                    }
                }
                assert_eq!(
                    stage.ticks,
                    rehearsed(&block(&first, &later), 520),
                    "{other}"
                );
            }
        }
    }
}

/// Before anything was sent a reader reads the start value of the version that plays (PORT-40), also where a
/// version without the reader came between.
#[test]
fn a_start_value_is_that_of_the_version_that_plays() {
    let of = |init: u32, body: &str| {
        format!("(defisland a :tick 60 :out [(n Int :init {init})] 0)\n{body}")
    };
    let read = "(+ (port a n) 1)";
    let [first, other] = [3, 5].map(|init| of(init, read));
    let without = of(3, "7");
    let [one, another] = [&first, &other].map(|text| played(text, &[], &[], 12).0.ticks);
    assert_ne!(one, another);

    let (goes, _) = played(&first, &[(4, &other, false)], &[], 12);
    assert_eq!(goes.came[0].0, Came::Swapped(4));
    assert_eq!(goes.ticks[..4], one[..4]);
    assert_eq!(goes.ticks[4..], another[4..]);

    for (text, alone) in [(&first, &one), (&other, &another)] {
        let (back, _) = played(&first, &[(2, &without, false), (4, text, false)], &[], 12);
        let came = back.came.iter().map(|(came, _)| came);
        assert!(came.eq(&[Came::Swapped(2), Came::Swapped(4)]));
        assert_eq!(back.ticks[4..], alone[4..]);
    }
}

/// STORE-19, SWAP-44, SWAP-45: what is found only between two versions stands beside the new one.
#[test]
fn a_version_has_the_findings_of_its_change() {
    let stored = |name: &str| {
        format!("(Stored {name} :type Int :else 0)\n(let [n (stored {name})] (Save {name} n) n)")
    };
    found_between(&stored("s"), &stored("t"));
    let hints = "(Moved [main n] [main m])\n(Moved [main o] [main m])\n";
    let renamed = COUNTS.replace("[n (+ (prev n 0) 1)] n", "[m (+ (prev m 0) 1)] m");
    found_between(COUNTS, &format!("{hints}{renamed}"));
    found_between(COUNTS, &format!("{hints}{COUNTS}"));
}

/// Plays `one` and then `other`, and holds what is told of that against what is found in the block of both.
fn found_between(one: &str, other: &str) {
    let (stage, _) = played(one, &[(2, other, true)], &[], 5);
    let found = |text: &str| match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Values { findings, .. } => findings,
        other => panic!("{other:?}"),
    };
    let whole = found(&block(one, &[(2, other, true)]));
    let lines = one.lines().count() as u32 + 1;
    let own: Vec<Finding> = whole
        .into_iter()
        .filter(|of| of.line > lines)
        .map(|of| Finding {
            line: of.line - lines,
            ..of
        })
        .collect();
    assert!(!own.is_empty(), "{other}");
    assert_eq!(stage.came[0].1, own);
    assert!(own.len() > found(other).len());
}

fn project(text: &str) -> Project {
    let file = File {
        name: "show".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// Of a performance: the versions wait from the beginning, and each time something was told of one, the next
/// change is sent, or where there is none a word that confirms a loss then. Gives everything but the ticks, how long
/// they took and that the show begins, and after which tick it was told.
fn performed(text: &str, first: Vec<Changed>, then: Vec<Option<Changed>>) -> Vec<(usize, Told)> {
    performed_with(text, &[], first, then)
}

/// The same with these lines.
fn performed_with(
    text: &str,
    all: &[&str],
    first: Vec<Changed>,
    then: Vec<Option<Changed>>,
) -> Vec<(usize, Told)> {
    let (says, lines) = channel();
    all.iter()
        .for_each(|line| says.send(Ok(line.to_string())).unwrap());
    let (send, changes) = channel();
    // While a version is read, the ticks do not count: how many come, that depends on the computer.
    let (mut is_read, mut counts, mut behind) = (!first.is_empty(), 0, 0);
    first.into_iter().for_each(|of| send.send(of).unwrap());
    let performance = Performance {
        size: fugator::Size::Unknown,
        keeps_up: false,
        ticks: Some(LONG),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: Some(&changes),
    };
    let mut then = then.into_iter();
    let (mut told, mut ticks) = (Vec::new(), 0);
    let mut hear = |of: Told| {
        match of {
            Told::Tick { number, .. } => {
                ticks += 1;
                assert_eq!(number, ticks);
                if counts == 20 {
                    behind += 1;
                } else if !is_read {
                    counts += 1;
                    if counts == 20 {
                        // Where nobody hears it any more, the last one has been.
                        let _ = says.send(Ok(END.to_string()));
                    }
                }
            }
            // A tick can take long on a computer that is busy.
            Told::Findings(_) | Told::Begins | Told::Lasted { .. } => {}
            _ => {
                is_read &= !matches!(
                    of,
                    Told::Swapped { .. } | Told::Kept { .. } | Told::Refused { .. }
                );
                told.push((ticks, of));
                if let Some(next) = then.next() {
                    let now = || Changed::Confirm(Instant::now());
                    send.send(next.unwrap_or_else(now)).unwrap();
                    is_read = true;
                }
            }
        }
        Ok(())
    };
    let show = project(text);
    perform(&show, &performance, None, in_short, None, &mut hear).unwrap();
    assert_eq!(counts, 20);
    // One more can be on its way before the end is heard.
    assert!(behind <= 1, "{behind}");
    told
}

fn version(text: &str, confirm: bool) -> Changed {
    let project = Ok(project(text));
    Changed::Version { project, confirm }
}

const COUNTS: &str = "(let [n (+ (prev n 0) 1)] n)";
const DOUBLED: &str = "(let [n (+ (prev n 0) 1)] (* 2 n))";

/// What is told of a version stands before the first tick it gives, with that number and with what a
/// recording needs. Of several that came at once only the last counts.
#[test]
fn a_performance_tells_of_a_version() {
    let first = vec![version("(", false), version(DOUBLED, false)];
    let told = performed(COUNTS, first, vec![Some(version("(prev 1 true)", true))]);
    let [(before, swapped), (_, kept)] = &told[..] else {
        panic!("{told:?}");
    };
    let expected = Told::Swapped {
        from: before + 1,
        findings: Vec::new(),
        project: project(DOUBLED),
        confirm: false,
    };
    assert_eq!(*swapped, expected);
    let Told::Kept { findings, .. } = kept else {
        panic!("{kept:?}");
    };
    assert!(findings.iter().any(|of| of.error && of.file == "show"));
    let [swapped, kept] = [swapped, kept].map(|of| of.json().to_string());
    assert_eq!(
        swapped,
        format!("{{\"swapped\": {}, \"findings\": []}}", before + 1)
    );
    assert!(kept.starts_with("{\"kept\": \"it has an error\", \"findings\": [{"));
}

/// Of a version for which no tick is left somebody is told all the same.
#[test]
fn a_version_that_comes_too_late_is_told_of() {
    let (_keep, lines) = channel();
    let (send, changes) = channel();
    let performance = Performance {
        size: fugator::Size::Unknown,
        keeps_up: false,
        ticks: Some(3),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: Some(&changes),
    };
    let mut told = Vec::new();
    let mut hear = |of: Told| {
        if matches!(of, Told::Tick { number: 3, .. }) {
            send.send(version(DOUBLED, false)).unwrap();
        }
        told.push(of);
        Ok(())
    };
    let show = project(COUNTS);
    perform(&show, &performance, None, in_short, None, &mut hear).unwrap();
    let is_kept = |of: &Told| matches!(of, Told::Kept { reason, .. } if reason.says == ENDED);
    assert!(told.last().is_some_and(is_kept), "{told:?}");
    assert!(!told[..told.len() - 1].iter().any(is_kept), "{told:?}");
}

/// SWAP-42: where the engine does not follow a hint yet, the version before plays on, and the line of that hint is told.
#[test]
fn a_version_stays_out_at_the_line_of_its_hint() {
    let program = |island: &str| {
        format!(
            "(defisland {island} :tick 60 :out [(p Int :init 0)]\n  \
             (let [n (+ (prev n 0) 1)] (send n -> p)))\n(port {island} p)"
        )
    };
    // What a hint for a whole island says, no rule tells.
    let hints = "(Moved [main zz] [main yy])\n(Moved [uhr] [takt])\n";
    let next = format!("{hints}{}", program("takt"));
    let told = performed(&program("uhr"), vec![version(&next, true)], Vec::new());
    let [(_, Told::Kept { reason, .. })] = &told[..] else {
        panic!("{told:?}");
    };
    assert!(
        reason.at.as_ref().is_some_and(|at| at.line == 2),
        "{reason:?}"
    );
}

/// The first version that reads the wall clock finds it set, whatever the ones before mean by its name.
#[test]
fn a_version_may_be_the_first_to_read_the_wall_clock() {
    let clock = "(let [n (+ (prev n 0) 1) t wall-clock] (+ n t.time.hour))";
    let own = "(Control wall-clock :default 0.5)\n(let [n (+ (prev n 0) 1)] n)";
    let is_set =
        |of: &Told| matches!(of, Told::Heard { line, .. } if line.starts_with("wall-clock "));
    for before in [COUNTS, own] {
        let told = performed(before, vec![version(clock, true)], Vec::new());
        let is_swapped = |of: &Told| matches!(of, Told::Swapped { .. });
        let ticks = |is: &dyn Fn(&Told) -> bool| told.iter().find(|(_, of)| is(of)).unwrap().0;
        assert!(ticks(&is_set) <= ticks(&is_swapped), "{told:?}");
    }
    // Who moves such a Control has not set the clock.
    let first = vec![version(clock, true)];
    let told = performed_with(own, &["wall-clock 0.7"], first, Vec::new());
    assert!(told.iter().any(|(_, of)| is_set(of)), "{told:?}");
    // A name that only begins like it is no clock, and neither is a comment.
    let other = "(let [n (+ (prev n 0) 1) wall-left 1] (+ n wall-left)) ; no wall-clock";
    let told = performed(COUNTS, vec![version(other, false)], Vec::new());
    assert!(!told.iter().any(|(_, of)| is_set(of)), "{told:?}");
}

/// SWAP-12: a version that would lose something can still be confirmed, once, and only until another one
/// has come.
#[test]
fn a_loss_can_be_confirmed_later() {
    let before = Instant::now();
    let is_loss = |of: &Told| matches!(of, Told::Kept { reason, .. } if reason.says == LOSS);
    let is_refused = |of: &Told| matches!(of, Told::Refused { line, .. } if line == CONFIRM);
    let is_swapped =
        |of: &Told, with: bool| matches!(of, Told::Swapped { confirm, .. } if *confirm == with);
    let of = |then| performed(COUNTS, vec![version("7", false)], then);

    let told = of(vec![None, None]);
    let [(_, loss), (_, swapped), (_, refused)] = &told[..] else {
        panic!("{told:?}");
    };
    assert!(
        is_loss(loss) && is_swapped(swapped, true) && is_refused(refused),
        "{told:?}"
    );

    let told = of(vec![Some(version(DOUBLED, false)), None]);
    let [(_, loss), (_, swapped), (_, refused)] = &told[..] else {
        panic!("{told:?}");
    };
    assert!(
        is_loss(loss) && is_swapped(swapped, false) && is_refused(refused),
        "{told:?}"
    );

    // Who said it before the loss was told meant another version.
    let told = of(vec![Some(Changed::Confirm(before)), None]);
    let [(_, loss), (_, refused), (_, swapped)] = &told[..] else {
        panic!("{told:?}");
    };
    assert!(
        is_loss(loss) && is_refused(refused) && is_swapped(swapped, true),
        "{told:?}"
    );

    let told = performed(COUNTS, vec![version("7", true)], Vec::new());
    assert!(told.len() == 1 && is_swapped(&told[0].1, true), "{told:?}");
}

/// An empty folder for a test.
fn folder(name: &str) -> PathBuf {
    let folder = format!("fugator-{}-changing-{name}", std::process::id());
    let folder = std::env::temp_dir().join(folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A file that is written, also in the place of another one and with a text of the same length, a file
/// that comes into a folder, and one that goes away: each gives the program once, and a file that is not
/// of the program, or that is written again as it was, gives nothing. So does the recording.
#[test]
fn a_change_of_a_file_is_seen() {
    let folder = folder("files");
    let write = |name: &str, text: &str| {
        // A clock of files tells apart what lies that far apart.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(folder.join(name), text).unwrap();
    };
    write("show.fuga", "(use b)\n(f 1)");
    write("b.fuga", "(module b)\n(defop f [(x Int)] -> Int x)");
    let show = folder.join("show.fuga");
    let others = [folder.clone()];
    let record = folder.join("evening.fuga");
    let (first, mut files) = Watched::gathered(&show, &others, Some(&record)).unwrap();
    assert!(files.can_change());
    // More looks than those that read the files behind a change.
    let mut seen = || (0..100).filter_map(|_| files.look()).collect::<Vec<_>>();
    assert!(seen().is_empty());

    write("show.fuga", "(use b)\n(f 2)");
    let changed = seen();
    assert_eq!(changed.len(), 1);
    assert_eq!(
        changed[0].as_ref().unwrap().text(),
        first.text().replace("(f 1)", "(f 2)")
    );

    write("b.fuga", "(module b)\n(defop f [(x Int)] -> Int (* 2 x))");
    let [Ok(changed)] = &seen()[..] else { panic!() };
    assert!(changed.text().contains("(* 2 x)"));

    // As an editor does that writes a new file first.
    write("show.new", "(use c)\n(f 2)");
    std::fs::rename(folder.join("show.new"), &show).unwrap();
    let [Ok(changed)] = &seen()[..] else { panic!() };
    assert_eq!(changed.files().count(), 1);
    write("c.fuga", "(module c)\n(defop f [(x Int)] -> Int 3)");
    let [Ok(changed)] = &seen()[..] else { panic!() };
    assert_eq!(changed.files().count(), 2);

    write("d.fuga", "(module d)");
    write("show.fuga", "(use c)\n(f 2)");
    write("evening.fuga", "(module c)");
    assert!(seen().is_empty());

    // Whoever writes a file often empties it first.
    write("show.fuga", "");
    let [Err(problem)] = &seen()[..] else {
        panic!()
    };
    assert!(problem.contains("show.fuga"), "{problem}");
    write("show.fuga", "(use c)\n(f 2)");
    assert_eq!(seen().len(), 1);

    std::fs::remove_file(&show).unwrap();
    let [Err(problem)] = &seen()[..] else {
        panic!()
    };
    assert!(problem.contains("show.fuga"), "{problem}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// A file that looks another way each time is not read until it stands still.
#[test]
fn a_file_is_not_read_while_it_is_written() {
    let folder = folder("written");
    let show = folder.join("show.fuga");
    std::fs::write(&show, "1").unwrap();
    let (_, mut files) = Watched::gathered(&show, &[], None).unwrap();
    for k in 1..20 {
        std::fs::write(&show, format!("(+ 1 {})", "1".repeat(k))).unwrap();
        assert_eq!(files.look(), None);
    }
    let changed = files.look().expect("it stands still").unwrap();
    assert_eq!(changed.text().trim(), format!("(+ 1 {})", "1".repeat(19)));
    std::fs::remove_dir_all(folder).unwrap();
}

/// Several files that are written together come together, however often one looks meanwhile.
#[test]
fn files_written_together_are_read_together() {
    const FILES: usize = 9;
    // On a computer that has much else to do they go on until one was read.
    const STEPS: usize = 300;
    let folder = folder("together");
    let path = |n: usize| match n {
        0 => folder.join("show.fuga"),
        _ => folder.join(format!("m{n}.fuga")),
    };
    // The first one uses all others, and each says of which step it is.
    let text = |n: usize, k: usize| match n {
        0 => {
            (1..FILES)
                .map(|n| format!("(use m{n})\n"))
                .collect::<String>()
                + &k.to_string()
        }
        _ => format!("(module m{n})\n(defop f{n} [] -> Int {k})"),
    };
    let step = |from: usize, to: usize| {
        let files = (0..FILES).map(|n| Rewritten {
            path: path(n),
            from: text(n, from),
            to: text(n, to),
        });
        files.collect::<Vec<_>>()
    };
    for of in step(0, 0) {
        std::fs::write(of.path, of.to).unwrap();
    }
    let others = [folder.clone()];
    let (_, mut files) = Watched::gathered(&path(0), &others, None).unwrap();
    let versions = AtomicUsize::new(0);
    let steps = std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            let begun = Instant::now();
            let goes_on = |k: &usize| {
                let is_read = versions.load(Ordering::Relaxed) > 0;
                *k < STEPS || !is_read && begun.elapsed() < Duration::from_secs(60)
            };
            let steps = (0..).take_while(goes_on).inspect(|&k| {
                put_all_back(&step(k, k + 1)).unwrap();
                std::thread::sleep(Duration::from_millis(1));
            });
            steps.count()
        });
        while !writer.is_finished() {
            let Some(version) = files.look() else {
                continue;
            };
            let version = version.unwrap();
            let read: Vec<&str> = version.files().map(|of| of.text.as_str()).collect();
            let k = read[0].lines().last().unwrap().parse().unwrap();
            let is_whole = (0..FILES).map(|n| text(n, k)).eq(read.iter().copied());
            assert!(is_whole, "{read:?}");
            versions.fetch_add(1, Ordering::Relaxed);
        }
        writer.join().unwrap()
    });
    assert!(versions.into_inner() > 0);

    // Where one of them holds another text by now, or is gone, all stay as they are.
    let stand =
        || (0..FILES - 1).all(|n| std::fs::read_to_string(path(n)).unwrap() == text(n, steps));
    let last = path(FILES - 1);
    std::fs::write(&last, "(module b)").unwrap();
    let problem = put_all_back(&step(steps, 0)).unwrap_err();
    assert_eq!(problem, format!("{}: {ANOTHER_TEXT}", last.display()));
    assert!(stand());
    std::fs::remove_file(&last).unwrap();
    assert!(put_all_back(&step(steps, 0)).is_err());
    assert!(stand());
    std::fs::remove_dir_all(folder).unwrap();
}

/// The recordings of the program are none of its modules, also those with a number behind their name.
#[test]
fn a_recording_is_no_version() {
    let folder = folder("recorded");
    let show = folder.join("show.fuga");
    let record = folder.join("evening.fuga");
    std::fs::write(&show, "1").unwrap();
    std::fs::write(folder.join("other.fuga"), "(defop other [] 1)").unwrap();
    for name in ["evening.fuga", "evening-2.fuga", "evening-3.fuga"] {
        assert_eq!(Record::unused(&record), folder.join(name));
        std::fs::write(folder.join(name), "1").unwrap();
    }
    // Named otherwise, and in another folder, so they count.
    std::fs::write(folder.join("evening-b.fuga"), "").unwrap();
    std::fs::create_dir(folder.join("sub")).unwrap();
    let apart = folder.join("sub").join("evening-2.fuga");
    std::fs::write(&apart, "").unwrap();
    let folders = [folder.clone(), folder.join("sub")];
    let files = files_of(&folders, Some(&record)).unwrap();
    let names = ["evening-b.fuga", "other.fuga", "show.fuga"];
    let mut expected: Vec<PathBuf> = names.map(|name| folder.join(name)).to_vec();
    expected.push(apart);
    assert_eq!(files, expected);
    std::fs::remove_dir_all(folder).unwrap();
}

/// A program begins with its recording beside it (MOD-33), also where its root has no name, or where a module names the
/// root (MOD-47): that has the modules of the program in itself, and is none of them.
#[test]
fn a_recording_is_no_module() {
    for (module, uses) in [("", ""), ("(module abend)\n", "(use abend)\n")] {
        let folder = folder("beside");
        let show = folder.join("show.fuga");
        let bild = format!("(module abend.bild)\n{uses}(defenum Sky (Night) (Dawn))");
        let text = format!("{module}(use abend.bild)\n(+ 1 2)");
        std::fs::write(&show, text).unwrap();
        std::fs::write(folder.join("bild.fuga"), bild).unwrap();
        let folders = [folder.clone()];
        let gathered = || Watched::gathered(&show, &folders, None).unwrap().0;
        let before = gathered();
        let text = before.text().to_string();
        let recording = as_recorded(&before.performing()).unwrap();
        std::fs::write(folder.join("evening.fuga"), recording).unwrap();
        let now = gathered();
        assert_eq!((now.text(), now.files().count()), (&*text, 2));
        std::fs::remove_dir_all(folder).unwrap();
    }
}

/// Files of a folder, each with its name and its text.
type Beside<'a> = &'a [(&'a str, &'a str)];

/// Which files a program gets beside its own, from a folder with these.
#[test]
fn a_file_is_the_module_that_it_is_whole() {
    let bild = "(module bild)\n(defenum Sky (Night) (Dawn))";
    let ton = "(module ton)\n(def laut 1.0)";
    let cases: &[(&str, Beside, &[&str])] = &[
        // What divides a block divides no file, and a string is no form.
        (
            "(use bild ton)",
            &[
                ("a", "(module bild)\n;; ---\n(def s \"the module bild\")"),
                ("b", ton),
            ],
            &["a", "b"],
        ),
        // Several versions of a module are not that module.
        (
            "(use bild)",
            &[("a", &format!("{bild}\n;; ===\n{bild}")), ("b", bild)],
            &["b"],
        ),
        // Where no file is the module, one is taken that has it first, and the others are found all the same.
        (
            "(use bild ton)",
            &[("a", &format!("(use ton)\n{bild}")), ("b", ton)],
            &["a", "b"],
        ),
        (
            "(use bild ton)",
            &[("a", &format!("{bild}\n;; ---\n(module mehr)")), ("b", ton)],
            &["a", "b"],
        ),
        (
            "(use bild)",
            &[("a", &format!("(sin 1.0)\n{bild}")), ("b", bild)],
            &["b"],
        ),
        // One that cannot be read comes before that: it is the one on which somebody works.
        (
            "(use bild)",
            &[("a", &format!("(use ton)\n{bild}")), ("b", &bild[1..])],
            &["b"],
        ),
        ("(use bild)", &[("a", &bild[1..]), ("b", bild)], &["b"]),
        // One that can be read and has no module of this name is none, whatever its words say.
        (
            "(use bild)",
            &[("a", "(def s \"now module bild plays\")"), ("b", ton)],
            &[],
        ),
    ];
    for (program, others, expected) in cases {
        let file = |(name, text): &(&str, &str)| File {
            name: name.to_string(),
            text: text.to_string(),
        };
        let others = others.iter().map(file).collect();
        let project = Project::new(file(&("show", program)), others).unwrap();
        let names: Vec<&str> = project.files().map(|file| &*file.name).collect();
        assert_eq!(names[1..], **expected, "{program} {:?}", project.text());
    }
}

/// What is no file can be read only once.
#[cfg(unix)]
#[test]
fn a_program_from_a_pipe_does_not_change() {
    let (_, files) = Watched::gathered("/dev/null".as_ref(), &[], None).unwrap();
    assert!(!files.can_change());
}

/// The command, which plays until it is dropped.
struct Playing {
    child: Child,
    /// What it says, line by line.
    out: Receiver<String>,
}

impl Playing {
    fn begin(args: &[&str]) -> Playing {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        let command = command.arg("play").args(args).stdin(Stdio::piped());
        let command = command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        let (send, out) = channel();
        // With data everything stands on standard output.
        let from: Box<dyn Read + Send> = match args.contains(&"--json") {
            true => Box::new(child.stdout.take().unwrap()),
            false => Box::new(child.stderr.take().unwrap()),
        };
        std::thread::spawn(move || {
            let mut lines = BufReader::new(from).lines().map_while(Result::ok);
            lines.try_for_each(|line| send.send(line))
        });
        Playing { child, out }
    }

    /// The next lines, up to one that begins so. A file is empty for a moment while it is written, and where that
    /// moment is long the command says that nothing stands in it: this is no answer to what is written there.
    fn until(&mut self, with: &str) -> Vec<String> {
        let end = Instant::now() + Duration::from_secs(60);
        let (mut lines, mut passed): (Vec<String>, Vec<String>) = Default::default();
        while lines.last().is_none_or(|line| !line.starts_with(with)) {
            // The ticks go on, so a wait for the next line alone would not end.
            let left = end.saturating_duration_since(Instant::now());
            let Ok(next) = self.out.recv_timeout(left) else {
                lines.retain(|line| !line.starts_with("{\"tick\": "));
                panic!("no {with} behind {lines:?} and some ticks, passed over: {passed:?}");
            };
            match next.contains(NOTHING_IN_IT) {
                true => passed.push(next),
                false => lines.push(next),
            }
        }
        lines
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A file that is saved while the command plays it changes the program, one with an error does not, and
/// one that loses something waits for a word. The recording has every version, and `fugator run` computes
/// the same ticks from it.
#[test]
fn the_command_plays_what_is_saved() {
    let folder = folder("command");
    let [show, record] = ["show.fuga", "recording.fuga"].map(|name| folder.join(name));
    let [show, record] = [&show, &record].map(|path| path.to_str().unwrap());
    std::fs::write(show, COUNTS).unwrap();
    let mut playing = Playing::begin(&[show, "--json", "--record", record]);
    let mut told = playing.until("{\"tick\": 3,");
    std::fs::write(show, DOUBLED).unwrap();
    told.extend(playing.until("{\"swapped\": "));
    std::fs::write(show, "(").unwrap();
    told.extend(playing.until("{\"kept\": \"it has an error\""));
    // Where it could not be recorded, it does not play either.
    std::fs::write(show, "\"\n;; @ 0 k\n\"").unwrap();
    told.extend(playing.until("{\"kept\": "));
    let kept = told.last().unwrap();
    assert!(kept.contains("a line ;; @ in it"), "{kept}");
    // Whoever writes a file empties it first, and may take a while.
    std::fs::write(show, "").unwrap();
    std::thread::sleep(8 * Watched::PAUSE);
    std::fs::write(show, "7").unwrap();
    told.extend(playing.until("{\"kept\": "));
    let mut lines = playing.child.stdin.take().unwrap();
    writeln!(lines, "{CONFIRM}").unwrap();
    told.extend(playing.until("{\"swapped\": "));
    told.extend(playing.until("{\"tick\": "));
    drop(playing);

    let recording = std::fs::read_to_string(record).unwrap();
    let ticks = told.iter().filter(|line| line.starts_with("{\"tick\": "));
    let values = ticks.map(|line| {
        let (_, value) = line.split_once("\"value\": \"").unwrap();
        value.split_once('"').unwrap().0.to_string()
    });
    let values: Vec<String> = values.collect();
    let again = rehearsed(&recording, values.len());
    let again = again
        .iter()
        .map(|tick| in_short(tick.value.as_ref().unwrap()));
    assert_eq!(again.collect::<Vec<_>>(), values, "{recording}");
    assert_eq!(recording.matches(";; === swap ").count(), 2);
    assert_eq!(recording.matches(" confirm\n").count(), 1);
    std::fs::remove_dir_all(folder).unwrap();
}

/// Without data the command tells on standard error what became of a version, and what helps.
#[test]
fn the_command_says_what_becomes_of_a_version() {
    let folder = folder("said");
    let show = folder.join("show.fuga");
    let show = show.to_str().unwrap();
    std::fs::write(show, COUNTS).unwrap();
    let mut playing = Playing::begin(&[show]);
    let mut lines = playing.child.stdin.take().unwrap();
    // Only then it looks at the file.
    writeln!(lines, "nothing").unwrap();
    playing.until("refused  nothing: ");
    std::fs::write(show, "(+ 1 true)").unwrap();
    playing.until("kept     it has an error");
    playing.until("finding  ");
    // Where the engine stops at it, the word and the line stand there.
    std::fs::write(show, "(+ 1\n   (hel 1))").unwrap();
    let told = playing.until("kept     ");
    assert!(told.last().unwrap().ends_with(": hel, line 2"), "{told:?}");
    std::fs::write(show, "7").unwrap();
    let told = playing.until("kept     ");
    let kept = told.last().unwrap();
    assert!(kept.contains(LOSS) && kept.contains(CONFIRM), "{kept}");
    writeln!(lines, "{CONFIRM}").unwrap();
    playing.until("swapped  from tick ");
    drop(playing);
    std::fs::remove_dir_all(folder).unwrap();
}

/// With `--confirm` no version waits.
#[test]
fn the_command_can_confirm_every_loss() {
    let folder = folder("confirm");
    let show = folder.join("show.fuga");
    let show = show.to_str().unwrap();
    std::fs::write(show, COUNTS).unwrap();
    let mut playing = Playing::begin(&[show, "--json", "--confirm"]);
    playing.until("{\"tick\": 3,");
    std::fs::write(show, "7").unwrap();
    let told = playing.until("{\"swapped\": ");
    assert!(
        told.iter().all(|line| !line.starts_with("{\"kept\"")),
        "{told:?}"
    );
    drop(playing);
    let run = Command::new(env!("CARGO_BIN_EXE_fugator"))
        .args(["run", show, "--confirm"])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(2));
    std::fs::remove_dir_all(folder).unwrap();
}

/// A program with a line of a script in one of its strings cannot stand in a recording.
#[test]
fn not_every_program_can_be_recorded() {
    assert_eq!(as_recorded(&project("1")).as_deref(), Ok("1\n"));
    let problem = as_recorded(&project("\"\n;; @ 0 k\n\"")).unwrap_err();
    assert!(problem.starts_with("show: "), "{problem}");
}
