//! `fugator::play`: a program that runs on while lines come in. What a program gives is not stated
//! here (AGENTS.md rule 30): what it gives while it plays is held against a rehearsal of the
//! recording (ZS-10).

use std::io::Write;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use fugator::command::{Performance, Told, in_short, perform};
use fugator::play::{Host, Incoming, VERSIONS, begins_at, play, recorded, script_line};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

/// A host without a clock: what comes in, by the tick of `show`, and what it has seen.
#[derive(Default)]
struct Rehearsed<'l> {
    lines: &'l [(u64, &'l str)],
    /// How many ticks of `show` there are.
    ends: u64,
    /// After how many ticks of `main` it breaks off.
    most: Option<usize>,
    findings: Option<Vec<Finding>>,
    ticks: Vec<Tick>,
    /// The lines that were taken, as those of a script.
    taken: String,
    refused: Vec<(u64, String, &'static str)>,
}

impl Host for Rehearsed<'_> {
    fn begins(&mut self, findings: &[Finding]) {
        assert!(self.findings.is_none() && self.ticks.is_empty());
        self.findings = Some(findings.to_vec());
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        assert!(self.findings.is_some());
        let now = self.lines.iter().filter(|(of, _)| *of == k);
        let line = |line: &str| Incoming::Line(line.to_string());
        (k < self.ends).then(|| now.map(|of| line(of.1)).collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        match judged {
            Ok(()) => self.taken += &(script_line(k, line).unwrap() + "\n"),
            Err(reason) => self.refused.push((k, line.to_string(), reason)),
        }
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        match self.most == Some(self.ticks.len()) {
            true => ControlFlow::Break(()),
            false => ControlFlow::Continue(()),
        }
    }
}

const SIZE: Size = Size::Of(5, 3);

fn program(text: &str) -> Program<'_> {
    Program { text, size: SIZE }
}

/// Plays a program for so many ticks of `main`, while these lines come in.
fn played<'l>(text: &str, ticks: usize, lines: &'l [(u64, &'l str)]) -> (Rehearsed<'l>, Outcome) {
    let mut host = Rehearsed {
        lines,
        ends: 2 * ticks as u64,
        ..Rehearsed::default()
    };
    let outcome = play(&program(text), None, &mut host);
    (host, outcome)
}

/// Programs without a line of a script: with values, effects and islands with several clocks, with a
/// warning, an error and what the engine lacks, one that stops in a later tick, and one that leaves the finite numbers.
const TEXTS: &[&str] = &[
    "",
    "(let [n (+ (prev n 0) 1)] n)",
    "(send 1.5 -> somewhere)\n(send 2 -> elsewhere)",
    "(defisland a :tick 240 :out [(e (Events Float))]\n  (let [c (+ (prev c 0.0) 0.1)] (send c -> e)))\n(count (port a e))",
    "(defisland a :tick 165 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] (send c -> n)))\n(port a n)",
    "(defisland a :tick 24 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] (send c -> n)))\n(port a n)",
    "(Control k :default 0.5)\n(control k)",
    "(module a)\n(use b)\n[(P :x 1)]\n;; ---\n(module b)\n(defrecord P (x Int))",
    "(generate (rel 1.0) (fn [p] p.uv.x))",
    "(not 1)\n(not 2)",
    "(let [t (+ (prev t 0) 1)]\n  (reset-when (= t 6) (every 2 t)))",
    "(",
    "(Pen)",
    "(defrecord V (pos Vec2) (color Color))\n(draw (mesh [(V :pos (vec2 -1.0 -1.0) :color (rgb 1.0 0.5 0.0)) (V :pos (vec2 1.0 -0.5) :color (rgb 0.0 0.5 1.0)) (V :pos (vec2 0.0 1.0) :color (rgba 0.0 1.0 0.0 0.5))]))",
    "(let [n (+ (prev n 0) 1)] (count (range (if (< 2 n) 2000000000 n))))",
    "(let [n (+ (prev n 0) 1)] (/ 1.0 (- 3.0 (float n))))",
];

#[test]
fn a_program_that_plays_gives_what_a_rehearsal_does() {
    let mut later = 0;
    for text in TEXTS {
        let (host, outcome) = played(text, 6, &[]);
        let whole = run(&program(text), &Recording::ticks(6));
        match (&whole, &outcome) {
            (
                Outcome::Values { findings, ticks },
                Outcome::Values {
                    findings: same,
                    ticks: none,
                },
            ) => {
                assert_eq!((findings, ticks), (same, &host.ticks), "{text:?}");
                assert_eq!(host.findings.as_ref(), Some(findings), "{text:?}");
                assert!(none.is_empty());
            }
            (Outcome::Stop { .. }, _) => {
                assert_eq!(whole, outcome, "{text:?}");
                later += usize::from(!host.ticks.is_empty());
            }
            _ => {
                assert_eq!(whole, outcome, "{text:?}");
                assert_eq!((host.findings, host.ticks), (None, Vec::new()), "{text:?}");
            }
        }
    }
    assert!(later > 0, "no text stops in a later tick");
}

/// Programs with the lines that come in while they play. Not every line can be taken.
type Played = (&'static str, &'static [(u64, &'static str)]);

const LIVE: &[Played] = &[
    (
        "(Control k :default 0.5 :range [0.0 1.0])\n(control k)",
        &[(1, "k 0.25"), (2, "k 7.0"), (2, "k 0.75"), (9, "k -1.0")],
    ),
    (
        "(Control k :default 0.0 :range [0.0 1.0] :slew 0.05)\n(+ (control k) (/ (control k) 3.0))",
        &[(0, "k 1.0"), (5, "k 0.1"), (6, "k (* 2.0 0.3)")],
    ),
    (
        "(Control n :default 2)\n(let [s (+ (prev s 0) (control n))] s)",
        &[
            (1, "n 5"),
            (1, "n 5.0"),
            (3, "n (+ 1 2)"),
            (4, "n"),
            (4, "n 1 2"),
        ],
    ),
    (
        "(Trigger flash)\n(let [n (+ (prev n 0) (count (port show flash)))] n)",
        &[
            (1, "flash"),
            (1, "flash"),
            (4, "flash 1"),
            (5, "flash "),
            (11, "flash"),
        ],
    ),
    (
        "(defenum Mode (A) (B (x Int)))\n(defenum Other (C))\n(Control mode :default (A))\n\
         (match (control mode) ((A) 0) ((B x) x))",
        &[
            (1, "mode (B 3)"),
            (3, "mode (C)"),
            (4, "mode (B 2.0)"),
            (5, "mode (A)"),
            (6, "mode 1"),
        ],
    ),
    (
        "(defisland world :tick 120 :in [(cmd (Events Int)) (x Int :init 3)] :out [(n Int :init 0)]\n  \
         (let [z (+ (prev z 0) (count cmd))] (send (+ z x) -> n)))\n(port world n)",
        &[
            (1, "world cmd 7"),
            (1, "world cmd 8"),
            (2, "world x 5"),
            (3, "world x 5.0"),
            (3, "world y 5"),
            (4, "wold x 5"),
        ],
    ),
    (
        "(Control k)\n(defop twice [(x Float)] -> Float (* 2.0 x))\n(control k :init 0.25)",
        &[
            (1, "k (twice 0.3)"),
            (2, "k (twice)"),
            (3, "k (prev k 1.0)"),
            (3, "k (control k)"),
            (4, "k (/ 1.0 0.0)"),
            (4, "k )"),
            (4, "k 0.5\n;; @ 5 k 0.75"),
            (5, "k 0.75 ; behind it a comment"),
            (6, ""),
        ],
    ),
    // The clock of the computer, in the forms of TIME-41.
    (
        "(let [n (+ (prev n 0) 1)] (if (< n 3) 0 wall-clock.time.second))",
        &[
            (3, "wall-clock 2026-12-24T18:29:59.98+01:00"),
            (4, "wall-clock 2026-12-24 18:29:59.98 +01:00"),
            (4, "wall-clock 18:30"),
            (4, "wall-clock"),
            (5, "wall-clock 2026-02-30T18:30:00Z"),
            (6, "wall-clock now"),
            (6, "wall-clock 9223372036854775807000"),
            (7, "wall-clock 1797965241"),
        ],
    ),
    // A line is read by the last module.
    (
        "(use teile)\n(defop halb [] -> Float 0.5)\n(Control k :default 0.0)\n(+ (control k) (halb))\n;; ---\n\
         (module teile)\n(defop viertel [] -> Float 0.25)",
        &[
            (1, "k (viertel)"),
            (2, "k (halb)"),
            (3, "k (+ (viertel) 1.0)"),
        ],
    ),
];

/// What came in while a program played, and was taken, computes the same run again.
#[test]
fn a_recording_gives_the_same_run_again() {
    for &(text, lines) in LIVE {
        let (host, outcome) = played(text, 7, lines);
        assert!(!host.taken.is_empty(), "{text}: no line was taken");
        let recording = recorded(text).unwrap() + &host.taken;
        let again = run(&program(&recording), &Recording::of_block(&recording, 7));
        let Outcome::Values { findings, .. } = outcome else {
            panic!("{text}: {outcome:?}");
        };
        let ticks = host.ticks;
        assert_eq!(ticks.len(), 7);
        assert_eq!(again, Outcome::Values { findings, ticks }, "{recording}");
    }
}

/// A program may call an operator of its own like a form of the kern: a value stands beside it as it is
/// written.
#[test]
fn a_value_is_the_same_whatever_the_program_defines() {
    let text = "(Control k :default 0.5)\n(control k)";
    let own = text.to_string() + "\n(defop do [(x Float)] -> Float (* x 2.0))";
    for lines in [
        [(1, "k 0.25"), (3, "k 1.0")],
        [(1, "k (+ 0.25 0.0)"), (3, "k 1.0")],
    ] {
        let (host, _) = played(&own, 4, &lines);
        assert!(host.refused.is_empty());
        assert_eq!(host.ticks, played(text, 4, &lines).0.ticks);
        let recording = recorded(&own).unwrap() + &host.taken;
        let again = run(&program(&recording), &Recording::of_block(&recording, 4));
        assert!(matches!(again, Outcome::Values { ticks, .. } if ticks == host.ticks));
    }
}

/// However many lines came in, the recording can be computed again.
#[test]
fn a_long_recording_gives_the_same_run_again() {
    let body = (0..10).fold("x".to_string(), |of, k| format!("(max {of} (* x 0.{k}))"));
    let text =
        format!("(Control k :default 0.5)\n(defop f [(x Float)] -> Float {body})\n(control k)");
    let written: Vec<String> = (0..600)
        .map(|k| match k % 2 {
            0 => format!("k 0.{k}"),
            _ => format!("k (f 0.{k})"),
        })
        .collect();
    let lines: Vec<(u64, &str)> = (0..).zip(written.iter().map(String::as_str)).collect();
    let (host, _) = played(&text, 300, &lines);
    assert!(host.refused.is_empty());
    let recording = recorded(&text).unwrap() + &host.taken;
    let again = run(&program(&recording), &Recording::of_block(&recording, 300));
    assert!(matches!(again, Outcome::Values { ticks, .. } if ticks == host.ticks));
}

/// Every line is judged once, in the order they come, and one that is not taken changes nothing.
#[test]
fn a_line_that_is_refused_changes_nothing() {
    let mut refused = 0;
    for &(text, lines) in LIVE {
        let (host, _) = played(text, 7, lines);
        let is_refused = |line: &&(u64, &str)| {
            let mut refused = host.refused.iter();
            refused.any(|(k, of, _)| (*k, of.as_str()) == **line)
        };
        let taken: Vec<_> = lines
            .iter()
            .filter(|line| !is_refused(line))
            .copied()
            .collect();
        assert_eq!(taken.len() + host.refused.len(), lines.len(), "{text}");
        refused += host.refused.len();
        let (without, _) = played(text, 7, &taken);
        assert_eq!(without.ticks, host.ticks, "{text}");
        assert_eq!(without.taken, host.taken, "{text}");
        assert!(without.refused.is_empty(), "{text}");
    }
    assert!(refused > 0);
}

/// A line that comes in changes what follows, and nothing before it.
#[test]
fn a_line_changes_what_follows() {
    for &(text, lines) in LIVE {
        let first = &lines[..1];
        let (with, _) = played(text, 7, first);
        let (without, _) = played(text, 7, &[]);
        assert!(with.refused.is_empty(), "{text}");
        assert_ne!(with.ticks, without.ticks, "{text}");
        // Tick k of `main` begins with tick 2k of `show`, and what `show` sends then comes later.
        let before = first[0].0.div_ceil(2) as usize;
        assert_eq!(with.ticks[..before], without.ticks[..before], "{text}");
    }
}

/// The lines `;; @` of a file belong to a rehearsal; the recording has them as other comments, each
/// in its line.
#[test]
fn a_script_in_the_file_plays_no_part() {
    let text = "(Control k :default 0.5)\n;; @ 0 k 0.25\n(control k)\n  ;;  @ 3 k 0.75";
    let (host, _) = played(text, 6, &[(4, "k 1.0")]);
    let without = "(Control k :default 0.5)\n\n(control k)";
    assert_eq!(host.ticks, played(without, 6, &[(4, "k 1.0")]).0.ticks);
    let recording = recorded(text).unwrap();
    assert_eq!(recording.lines().count(), text.lines().count());
    assert_eq!(Recording::of_block(&recording, 6), Recording::ticks(6));
    // A string would change with such a line.
    assert_eq!(recorded("\"\n;; @ 0 k 0.25\n\""), None);
    assert_eq!(recorded("1").as_deref(), Some("1\n"));
}

#[test]
fn a_run_ends_where_the_host_says() {
    let text = "(let [n (+ (prev n 0) 1)] n)";
    let whole = played(text, 6, &[]).0.ticks;
    for most in 1..=6 {
        let mut host = Rehearsed {
            ends: 12,
            most: Some(most),
            ..Rehearsed::default()
        };
        play(&program(text), None, &mut host);
        assert_eq!(host.ticks, whole[..most]);
    }
    // Every second tick of `show` begins with one of `main`.
    for ends in 0..=12 {
        let mut host = Rehearsed {
            ends,
            ..Rehearsed::default()
        };
        play(&program(text), None, &mut host);
        assert_eq!(host.ticks, whole[..ends.div_ceil(2) as usize]);
    }
}

#[test]
fn versions_are_only_rehearsed() {
    let (host, outcome) = played("1\n;; === swap 2\n2", 6, &[]);
    assert!(host.findings.is_none() && host.ticks.is_empty());
    let Outcome::Stop { reason, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(reason, VERSIONS);
}

/// `show` has 120 ticks in a second (PORT-27).
#[test]
fn a_tick_begins_when_its_time_has_come() {
    assert_eq!(begins_at(0).as_nanos(), 0);
    assert_eq!(begins_at(1).as_nanos(), 1_000_000_000 / 120);
    // A day later it is still on time.
    let day = 24 * 60 * 60;
    assert_eq!(
        begins_at(120 * day).as_nanos(),
        u128::from(day) * 1_000_000_000
    );
}

fn project(text: &str) -> Project {
    let file = File {
        name: "show".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// What is told of a performance of so many ticks while these lines wait from the beginning, each with
/// the time since then; `hears` is called with each.
fn performed(
    text: &str,
    ticks: usize,
    lines: &[&str],
    hears: impl FnMut(&Told) -> Result<(), String>,
) -> (Vec<(Told, Duration)>, Result<(), String>) {
    performed_as(false, text, ticks, lines, hears)
}

/// The same, and whether it keeps up with the time.
fn performed_as(
    keeps_up: bool,
    text: &str,
    ticks: usize,
    lines: &[&str],
    mut hears: impl FnMut(&Told) -> Result<(), String>,
) -> (Vec<(Told, Duration)>, Result<(), String>) {
    let (send, receive) = channel();
    for line in lines {
        send.send(Ok(line.to_string())).unwrap();
    }
    let performance = Performance {
        size: SIZE,
        keeps_up,
        ticks: Some(ticks),
        lines: &receive,
        writes: false,
        confirm: false,
        changes: None,
    };
    let mut told = Vec::new();
    let mut begun = None;
    let mut hear = |of: Told| {
        let begun = begun.get_or_insert_with(Instant::now);
        told.push((of.clone(), begun.elapsed()));
        hears(&of)
    };
    let result = perform(
        &project(text),
        &performance,
        None,
        in_short,
        None,
        &mut hear,
    );
    (told, result)
}

const COUNTS: &str = "(Trigger flash)\n(let [n (+ (prev n 0) (count (port show flash)))] n)";

/// No tick is there before its time has come, and each is there in its order.
#[test]
fn a_performance_keeps_the_time() {
    let (mut told, result) = performed(COUNTS, 12, &[], |_| Ok(()));
    assert_eq!(result, Ok(()));
    // On a busy computer a tick can take long, which is told, too.
    told.retain(|(of, _)| !matches!(of, Told::Lasted { .. }));
    assert!(matches!(&told[0].0, Told::Findings(findings) if findings.is_empty()));
    assert_eq!(told[1].0, Told::Begins);
    assert_eq!(told.len(), 14);
    for (k, (of, since)) in told[2..].iter().enumerate() {
        let Told::Tick { number, late, .. } = of else {
            panic!("{of:?}");
        };
        assert_eq!(*number, k + 1);
        let begins = begins_at(2 * k as u64);
        assert!(*since >= begins, "tick {number} after {since:?}");
        // One that is late was done after the next one was to begin.
        assert!(late.is_none_or(|late| late > begins_at(2) && late <= *since - begins));
    }
}

/// LAG-02, LAG-08, LAG-10, LAG-29: where the computer stands still, a show that keeps up leaves out what has been due for too
/// long, each island as its head says, and the recording gives the same ticks. One that need not keep up computes them all.
#[test]
fn a_performance_goes_on_where_it_would_be_without_a_standstill() {
    let counts = |name: &str, head: &str| {
        format!(
            "(defisland {name} :tick {head} :out [(n Int :init 0)]\n  (let [n (+ (prev n 0) 1)] (send n -> n)))\n"
        )
    };
    let text = counts("a", "120")
        + &counts("b", "120 :max-catchup 0")
        + &counts("c", "120 :max-catchup 3.0")
        + "(let [n (+ (prev n 0) 1)]\n  [(round-int (* 60.0 (seconds now))) (round-int (* 60.0 (seconds tick-dt))) n (port a n) (port b n) (port c n)])";
    let (mut evenings, begun) = (vec![true, false], Instant::now());
    while let Some(keeps_up) = evenings.pop() {
        let hang = Duration::from_millis(400);
        let (told, result) = performed_as(keeps_up, &text, 30, &[], |of| {
            if let Told::Tick { number: 4 | 20, .. } = of {
                std::thread::sleep(hang);
            }
            Ok(())
        });
        assert_eq!(result, Ok(()));
        let (mut lines, mut values) = (Vec::new(), Vec::new());
        let mut last = Duration::ZERO;
        for (of, since) in told {
            match of {
                Told::Heard { at, line, .. } | Told::Lasted { at, line, .. } => {
                    lines.push((at, line))
                }
                Told::Tick { shown, .. } => {
                    values.push(shown.value.unwrap());
                    last = since;
                }
                _ => {}
            }
        }
        // A computer that is busy with something else can let an island take long.
        lines.sort_by_key(|of| of.0);
        let script = lines
            .iter()
            .map(|(at, line)| script_line(*at, line).unwrap() + "\n");
        let script: String = script.collect();
        assert_eq!(script.contains(":stands"), keeps_up, "{script}");
        let recording = recorded(&text).unwrap() + &script;
        let rehearsed = run(&program(&recording), &Recording::of_block(&recording, 30));
        let Outcome::Values { ticks, .. } = rehearsed else {
            panic!("{recording}\n{rehearsed:?}");
        };
        let shown = |tick: &Tick| in_short(tick.value.as_ref().unwrap());
        assert_eq!(ticks.iter().map(shown).collect::<Vec<_>>(), values);
        // Then an island leaves out ticks for that as well, and the evening is played again, for a while: where the computer
        // never comes to rest, that the recording gives the same is all that can be said of it.
        let is_long = script.contains(":takes");
        if is_long && begun.elapsed() < Duration::from_secs(60) {
            evenings.push(keeps_up);
            continue;
        }
        let numbers = |value: &Value| -> Vec<i64> {
            let Value::List(of) = value else {
                panic!("{value:?}");
            };
            let number = |of: &Value| match of {
                Value::Int(of) => i64::from(*of),
                other => panic!("{other:?}"),
            };
            of.iter().map(number).collect()
        };
        let [at, _, computed, a, b, c] = numbers(ticks[29].value.as_ref().unwrap())[..] else {
            panic!("{:?}", ticks[29]);
        };
        // The show is as far as the time, whatever the computer did.
        let due = (last.as_secs_f64() * 60.0) as i64;
        assert_eq!(computed, 30);
        match keeps_up {
            _ if is_long => assert!(at <= due, "{at} {due}"),
            true => assert!(b < a && a < c && at > 29 && at <= due, "{at} {due}"),
            false => assert!(a == b && b == c && at == 29),
        }
    }
}

/// LAG-22: the same with as many ticks as `:rate` says. The run ends with the last tick of `show` before the next one would
/// begin, and none is late that was done before that.
#[test]
fn a_performance_keeps_the_time_of_its_rate() {
    for (rate, ticks) in [(30, 6), (45, 9), (144, 31), (20, 1)] {
        let text = format!(
            "(Venue F (Output w :display 1 :rate {rate}))\n\
             (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n(seconds now)"
        );
        let (begun, (told, result)) = (Instant::now(), performed(&text, ticks, &[], |_| Ok(())));
        let took = begun.elapsed();
        assert_eq!(result, Ok(()));
        let one = Duration::from_secs(1) / rate;
        let shown = told.iter().filter_map(|(of, since)| match of {
            Told::Tick { late, .. } => Some((late, since)),
            _ => None,
        });
        let shown: Vec<_> = shown.collect();
        assert_eq!(shown.len(), ticks, "{rate}");
        assert!(
            took + begins_at(1) >= one * ticks as u32,
            "{rate}: {took:?}"
        );
        for (k, (late, since)) in shown.into_iter().enumerate() {
            // A tick between two of `show` is computed with the first of them.
            let begins = one * k as u32;
            assert!(*since + begins_at(1) >= begins, "{rate}: {since:?}");
            let nearly = Duration::from_micros(1);
            let next = (0..).map(begins_at);
            let next = next.take_while(|at| *at <= begins + one + nearly).last();
            assert!(
                late.is_none_or(|late| begins + late + nearly > next.unwrap()
                    && late <= since.saturating_sub(begins) + nearly),
                "{rate}, tick {k}: {late:?}"
            );
        }
    }
}

/// What takes too long makes the ticks behind it late, and leaves none of them out.
#[test]
fn a_late_tick_is_computed_and_says_so() {
    let (told, _) = performed(COUNTS, 6, &["flash"], |of| {
        if matches!(of, Told::Tick { number: 1, .. }) {
            std::thread::sleep(begins_at(5));
        }
        Ok(())
    });
    let mut shown = Vec::new();
    for (of, _) in &told {
        if let Told::Tick {
            number,
            shown: of,
            late,
        } = of
        {
            shown.push(of.value.clone().unwrap());
            // The second one was to begin with tick 2 of `show`, and came after tick 5.
            assert!(*number != 2 || late.is_some());
        }
    }
    let Outcome::Values { ticks, .. } = run(
        &program(COUNTS),
        &Recording::of_block(&(COUNTS.to_string() + "\n;; @ 0 flash"), 6),
    ) else {
        panic!();
    };
    let ticks = ticks
        .iter()
        .map(|tick| in_short(&tick.value.clone().unwrap()));
    assert_eq!(shown, ticks.collect::<Vec<_>>());
}

/// Lines that come faster than the run can take them wait, and none is lost.
#[test]
fn many_lines_are_all_taken() {
    let lines: Vec<String> = (0..2500).map(|k| format!("k {k}")).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let text = "(Control k :default 0)\n(control k)";
    let (told, _) = performed(text, 4, &lines, |_| Ok(()));
    let mut took = Vec::new();
    let mut before = 0;
    let mut ticks = 0;
    for (of, _) in &told {
        ticks += usize::from(matches!(of, Told::Tick { .. }));
        if let Told::Took { at, after, line } = of {
            assert_eq!(*after, ticks);
            assert!(before <= *at);
            before = *at;
            took.push(line.as_str());
        }
    }
    assert!(before > 0, "all in one tick");
    assert_eq!(took, lines);
}

/// It ends as a rehearsal of so many ticks does, also where something stops after the last of them has
/// begun.
#[test]
fn a_performance_ends_with_its_last_tick() {
    for stops_at in 1..=8 {
        let text = format!(
            "(defisland a :tick 120 :out [(n Int :init 0)]\n  (let [c (+ (prev c 0) 1)] \
             (send (count (range (if (< {stops_at} c) 2000000000 c))) -> n)))\n(port a n)"
        );
        let (told, _) = performed(&text, 3, &[], |_| Ok(()));
        let has_stopped = matches!(told.last(), Some((Told::Stops(_), _)));
        // On a busy computer a tick of the island can take long, and then it leaves out others, as the recording says (LAG-29).
        let mut lines: Vec<_> = told
            .iter()
            .filter_map(|(of, _)| match of {
                Told::Lasted { at, line, .. } => Some((*at, line)),
                _ => None,
            })
            .collect();
        lines.sort_by_key(|of| of.0);
        let lines = lines
            .iter()
            .map(|(at, line)| script_line(*at, line).unwrap());
        let recording = lines.fold(text.clone(), |all, line| all + "\n" + &line);
        let stops = |text: &str| {
            let recording = Recording::of_block(text, 3);
            matches!(run(&program(text), &recording), Outcome::Stop { .. })
        };
        assert_eq!(has_stopped, stops(&recording), "{recording}");
        // Tick `stops_at` of `show`, counted from 0, is the first in which it stops.
        assert_eq!(stops(&text), stops_at < 6, "{text}");
    }
}

/// Where what is told cannot be heard, the performance ends with that problem and tells nothing more.
#[test]
fn a_performance_ends_with_a_problem() {
    for most in 1..=5 {
        let mut heard = 0;
        let (told, result) = performed(COUNTS, 12, &["flash", "nothing"], |_| {
            heard += 1;
            match heard == most {
                true => Err("no room".to_string()),
                false => Ok(()),
            }
        });
        assert_eq!(result, Err("no room".to_string()));
        assert_eq!(told.len(), most);
    }
    // Nor is a picture kept after it.
    let (send, lines) = channel();
    send.send(Ok("nothing".to_string())).unwrap();
    let performance = Performance {
        size: SIZE,
        keeps_up: false,
        ticks: Some(3),
        lines: &lines,
        writes: false,
        confirm: false,
        changes: None,
    };
    let picture = project("(generate (rel 1.0) (fn [p] p.uv.x))");
    let mut kept = 0;
    let mut keep = |_, _| {
        kept += 1;
        Ok(None)
    };
    let mut hear = |of| match of {
        Told::Refused { .. } => Err("no room".to_string()),
        _ => Ok(()),
    };
    let result = perform(
        &picture,
        &performance,
        None,
        in_short,
        Some(&mut keep),
        &mut hear,
    );
    assert_eq!((result, kept), (Err("no room".to_string()), 0));
}

/// An error, what the engine lacks from the beginning, and what it lacks later.
#[test]
fn a_performance_tells_why_there_is_nothing_to_perform() {
    let told = |text: &str| {
        let (told, result) = performed(text, 3, &[], |_| Ok(()));
        assert_eq!(result, Ok(()));
        told.into_iter().map(|(of, _)| of).collect::<Vec<_>>()
    };
    let error = told("1\n(");
    let [Told::Findings(findings)] = error.as_slice() else {
        panic!("{error:?}");
    };
    let [finding] = findings.as_slice() else {
        panic!("{findings:?}");
    };
    assert!(finding.error && finding.file == "show");
    let stop = told("(Pen)");
    assert!(matches!(
        stop.as_slice(),
        [Told::Findings(_), Told::Stops(_)]
    ));
    let later = told("(let [n (+ (prev n 0) 1)] (count (range (if (< 2 n) 2000000000 n))))");
    assert!(matches!(
        later.as_slice(),
        [
            Told::Findings(_),
            Told::Begins,
            Told::Tick { .. },
            Told::Tick { .. },
            Told::Stops(_)
        ]
    ));
}

/// An empty folder for a test.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("fugator-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// The command with these lines on standard input.
fn fugator(args: &[&str], lines: impl AsRef<[u8]>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
    let command = command.args(args).stdin(Stdio::piped());
    let command = command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    // One that ends at once may not read them.
    let _ = child.stdin.take().unwrap().write_all(lines.as_ref());
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

/// The command records what came in, and `fugator run` prints the same for the recording. As text, what
/// is told of a line stands apart from the ticks.
#[test]
fn the_command_records_a_performance() {
    let folder = folder("record");
    let show = folder.join("show.fuga");
    let record = folder.join("recording.fuga");
    let [show, record] = [&show, &record].map(|path| path.to_str().unwrap());
    std::fs::write(show, COUNTS.to_string() + "\n;; @ 0 flash").unwrap();
    // The end of what comes in does not end the run.
    let lines = "flash\r\n\nflush\nflash";
    let args = ["play", show, "--ticks", "10", "--record", record];
    let played = fugator(&args, lines);
    assert!(played.status.success(), "{played:?}");
    let told = text(&played.stderr);
    assert!(told.contains("refused  flush: "), "{told}");
    assert!(told.lines().all(|line| !line.starts_with("tick")), "{told}");
    let recording = std::fs::read_to_string(record).unwrap();
    let lines = || recording.lines().filter(|line| line.starts_with(";; @ "));
    assert_eq!(
        lines().filter(|line| line.ends_with(" flash")).count(),
        2,
        "{recording}"
    );
    // On a busy computer it also has a line for each time in which that has stood still or a tick has taken long.
    let of_all = [" flash", " :stands ", " :takes "];
    assert!(
        lines().all(|line| of_all.iter().any(|of| line.contains(of))),
        "{recording}"
    );
    let run = fugator(&["run", record, "--ticks", "10"], "");
    assert_eq!(text(&run.stdout), text(&played.stdout));
    assert_eq!(text(&run.stdout).lines().count(), 10);

    // A recording is never written over.
    let again = fugator(&args, "flash");
    assert_eq!(again.status.code(), Some(2));
    assert!(text(&again.stderr).contains("recording.fuga"), "{again:?}");
    assert_eq!(std::fs::read_to_string(record).unwrap(), recording);
    std::fs::remove_dir_all(folder).unwrap();
}

/// ZS-10: a program that reads the wall clock has the one of the computer, in its time zone. That is a line of the
/// recording, which gives the same run again. `TZ` says the zone to a system that is no Windows.
#[cfg(unix)]
#[test]
fn the_command_sets_the_wall_clock_as_the_computer_has_it() {
    let folder = folder("clock");
    let show = folder.join("show.fuga");
    std::fs::write(
        &show,
        "(let [t wall-clock] (send t.date -> day) (send t.time.hour -> hour) t)",
    )
    .unwrap();
    let performed = |name: &str, zone: &str, lines: &str| {
        let record = folder.join(name);
        let [show, record] = [&show, &record].map(|path| path.to_str().unwrap());
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        let command = command.args(["play", show, "--ticks", "6", "--record", record]);
        let command = command.env("TZ", zone).stdin(Stdio::piped());
        let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(lines.as_bytes()).unwrap();
        drop(stdin);
        let played = child.wait_with_output().unwrap();
        assert!(played.status.success(), "{zone}: {played:?}");
        let run = fugator(&["run", record, "--ticks", "6"], "");
        assert_eq!(text(&run.stdout), text(&played.stdout), "{zone}");
        assert_eq!(text(&run.stdout).lines().count(), 6);
        std::fs::read_to_string(record).unwrap()
    };
    for (k, (zone, ahead, changes)) in [
        ("UTC0", "+00:00", false),
        ("", "+00:00", false),
        ("<+0530>-5:30", "+05:30", false),
        ("<-03>3<-02>,M3.5.0/-2,M10.5.0/-1", "", true),
    ]
    .into_iter()
    .enumerate()
    {
        let recording = performed(&format!("{k}.fuga"), zone, "");
        let mut lines = recording.lines().filter(|line| line.starts_with(";; @ "));
        let first = lines.next().unwrap();
        assert!(first.starts_with(";; @ 0 wall-clock 2"), "{recording}");
        assert!(changes || first.ends_with(ahead), "{recording}");
        assert_eq!(first.contains(", "), changes, "{recording}");
    }
    // Whoever sets the clock has it from then on.
    let own = "wall-clock 2001-02-03T04:05:06+07:00";
    let recording = performed("own.fuga", "UTC0", own);
    let mut lines = recording
        .lines()
        .filter(|line| line.contains(" wall-clock "));
    assert!(lines.next_back().unwrap().ends_with(own), "{recording}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// A program that has no wall clock, or means something else by its name, is told nothing of it.
#[test]
fn only_a_program_that_reads_the_wall_clock_has_it() {
    for (text, lines) in [
        (COUNTS, 0),
        ("(Control wall-clock :default 0.5)\n(control wall-clock)", 0),
        ("(Control start :default 0.5)\nwall-clock.date", 1),
        ("(defop second [(t WallTime)] -> Int 7)\n1", 1),
    ] {
        let (told, result) = performed(text, 3, &[], |_| Ok(()));
        assert_eq!(result, Ok(()));
        let heard = |(of, _): &&(Told, Duration)| matches!(of, Told::Heard { at: 0, after: 0, line } if line.starts_with("wall-clock "));
        assert_eq!(told.iter().filter(heard).count(), lines, "{text}: {told:?}");
        let is_refused = |(of, _): &(Told, Duration)| matches!(of, Told::Refused { .. });
        assert!(!told.iter().any(is_refused), "{text}: {told:?}");
    }
}

/// Someone says that a device is there that the engine does not open itself (DEVICE-52): that counts, too, where the
/// line has come before the first tick, and the lines behind it are for that device.
#[test]
fn a_line_that_waits_as_the_program_begins_says_that_a_device_is_there() {
    for (device, line) in [
        ("(Keyboard d)", "d pressed \"1\""),
        (
            "(Touch d)",
            "d held [(TouchPoint :id 1 :pos (vec2 0.0 0.0))]",
        ),
        ("(AudioIn d)", "d level 0.5"),
        ("(Gpio d :pin 17)", "d held true"),
    ] {
        let text = format!("{device}\n(if (ok? d) 1 0)");
        let (told, result) = performed(&text, 3, &["d :back", line], |_| Ok(()));
        assert_eq!(result, Ok(()));
        let told: Vec<Told> = told.into_iter().map(|(of, _)| of).collect();
        let took = |of: &str| {
            told.iter()
                .position(|told| matches!(told, Told::Took { at: 0, line, .. } if line == of))
        };
        let gone = told
            .iter()
            .position(|told| matches!(told, Told::Heard { at: 0, line, .. } if line == "d :gone"));
        assert!(gone.is_some() && gone < took("d :back"), "{told:?}");
        assert!(took("d :back") < took(line), "{told:?}");
    }
}

/// A line that someone types calls what a module defines by the name of that module, whichever is the last one, or as the
/// module of the Control does (ADR-0186), and the recording gives the same again (ZS-10).
#[test]
fn the_command_reads_a_line_with_the_names_of_the_modules() {
    let folder = folder("modules");
    let write = |name: &str, text: &str| {
        let path = folder.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    };
    let show = write(
        "show.fuga",
        "(module show)\n(use b c)\n(Control k :default 0.0)\n(defop halb [] -> Float 0.5)\n(+ (control k) (viertel))",
    );
    let b = write("b.fuga", "(module b)\n(defop viertel [] -> Float 0.25)");
    let c = write("c.fuga", "(module c)");
    let record = folder.join("recording.fuga");
    let record = record.to_str().unwrap();
    let args = ["play", &show, &b, &c, "--ticks", "10", "--record", record];
    let played = fugator(
        &args,
        "k (b/viertel)\nk (viertel)\nk (achtel)\nk (+ (show/halb) (b/viertel))\n",
    );
    assert!(played.status.success(), "{played:?}");
    let told = text(&played.stderr);
    let refused = told.lines().filter(|line| line.starts_with("refused"));
    assert_eq!(refused.count(), 1, "{told}");
    let run = fugator(&["run", record, "--ticks", "10"], "");
    assert_eq!(text(&run.stdout), text(&played.stdout));
    std::fs::remove_dir_all(folder).unwrap();
}

/// As data, one line for each thing that is told.
#[test]
fn the_command_tells_a_performance_as_data() {
    let folder = folder("data");
    let show = folder.join("show.fuga");
    let show = show.to_str().unwrap();
    std::fs::write(show, COUNTS).unwrap();
    let played = fugator(&["play", show, "--ticks", "5", "--json"], "flash\nflush\n");
    let out = text(&played.stdout);
    let begins = |with: &str| out.lines().filter(|line| line.starts_with(with)).count();
    assert!(out.starts_with("{\"findings\": []}\n"), "{out}");
    assert_eq!(begins("{\"took\": \"flash\", \"at\": "), 1, "{out}");
    assert_eq!(begins("{\"refused\": \"flush\", \"reason\": "), 1, "{out}");
    for k in 1..=5 {
        assert_eq!(begins(&format!("{{\"tick\": {k}, \"value\": ")), 1, "{out}");
    }
    // The computer may have stood still meanwhile, or a tick have taken long, which is told, too (LAG-29).
    let of_the_time = begins("{\"heard\": \":stands ") + begins("{\"lasted\": ");
    assert_eq!(out.lines().count() - of_the_time, 8, "{out}");
    // What has an error or stops before its first tick leaves no recording.
    for (program, told) in [("(", 1), ("(Pen)", 2)] {
        std::fs::write(show, program).unwrap();
        let record = folder.join("recording.fuga");
        let args = ["play", show, "--json", "--record", record.to_str().unwrap()];
        let played = fugator(&args, "");
        assert_eq!(played.status.code(), Some(1), "{played:?}");
        assert_eq!(text(&played.stdout).lines().count(), told, "{played:?}");
        assert!(!record.exists());
    }
    std::fs::remove_dir_all(folder).unwrap();
}

/// Why there is no picture is told once, and beside the ticks.
#[test]
fn the_command_says_why_there_is_no_picture() {
    let folder = folder("pictures");
    let show = folder.join("show.fuga");
    std::fs::write(&show, "(generate (rel 1.0) (fn [p] 1))").unwrap();
    let out = folder.join("out");
    let paths = [&show, &out].map(|path| path.to_str().unwrap());
    let args = ["play", paths[0], "--pictures", paths[1], "--size", "5x3"];
    let played = fugator(&[&args[..], &["--ticks", "3"]].concat(), "");
    assert!(played.status.success(), "{played:?}");
    let said = text(&played.stderr);
    let why = said.lines().filter(|line| line.starts_with("picture "));
    assert_eq!(why.count(), 1, "{said}");
    assert!(said.contains("picture  none from tick 1 on: "), "{said}");
    assert_eq!(text(&played.stdout).lines().count(), 3);
    std::fs::remove_dir_all(folder).unwrap();
}

/// What is no text is refused as any other line, and what comes behind it still comes in.
#[test]
fn a_line_that_is_no_text_is_refused() {
    let folder = folder("bytes");
    let show = folder.join("show.fuga");
    let show = show.to_str().unwrap();
    std::fs::write(show, COUNTS).unwrap();
    let args = ["play", show, "--ticks", "6", "--json"];
    let played = fugator(&args, b"flash\nfl\xffash\nflash\n");
    let out = text(&played.stdout);
    let begins = |with: &str| out.lines().filter(|line| line.starts_with(with)).count();
    assert_eq!(begins("{\"took\": \"flash\""), 2, "{out}");
    assert_eq!(begins("{\"refused\": \"fl\u{fffd}ash\""), 1, "{out}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// A finding names its file where there are several, as `run` prints it.
#[test]
fn the_command_prints_the_findings_of_a_performance() {
    let folder = folder("findings");
    let write = |name: &str, text: &str| {
        let path = folder.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    };
    let one = write("one.fuga", "(prev 1 1)");
    let two = write("two.fuga", "(use b)\n(f (prev 1 1))");
    let b = write("b.fuga", "(module b)\n(defop f [(x Int)] -> Int x)");
    for files in [&[&one][..], &[&two, &b]] {
        let files = || files.iter().map(|file| file.as_str());
        let run: Vec<&str> = ["run", "--ticks", "2"].into_iter().chain(files()).collect();
        let play: Vec<&str> = ["play", "--ticks", "2"]
            .into_iter()
            .chain(files())
            .collect();
        let [run, play] = [run, play].map(|args| fugator(&args, ""));
        assert!(text(&run.stdout).starts_with("finding"), "{run:?}");
        assert_eq!(run.stdout, play.stdout);
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_command_refuses_what_it_cannot_play() {
    let folder = folder("refuses");
    let show = folder.join("show.fuga");
    let show = show.to_str().unwrap();
    std::fs::write(show, "\"\n;; @ 0 k\n\"").unwrap();
    let record = folder.join("recording.fuga");
    let record = record.to_str().unwrap();
    for args in [
        &["play"][..],
        &["play", "-"],
        &["run", show, "--record", record],
        &["play", show, "--record"],
        &["play", show, "--record", record, "--ticks", "1"],
    ] {
        let refused = fugator(args, "");
        assert_eq!(refused.status.code(), Some(2), "{args:?}");
        assert!(refused.stdout.is_empty(), "{args:?}");
        assert!(!refused.stderr.is_empty(), "{args:?}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}
