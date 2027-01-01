//! What an island with `:resume true` leaves while its program plays (STORE-22 to STORE-24, STORE-27, STORE-28): wherever the
//! engine breaks off, the next start goes on with the tick behind the last one. What a program gives is not stated here
//! (AGENTS.md rule 30): two performances one after the other are held against one that did not break off.

use std::fs;
use std::net::UdpSocket;
use std::ops::ControlFlow;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use fugator::kept;
use fugator::media::{SECOND, Stretch};
use fugator::medium::{Inside, Medium};
use fugator::play::{
    Change, Contents, Host, Incoming, New, Peripheral, Sent, Snapshot, Unreadable, play,
};
use fugator::{Finding, Outcome, Program, Size, Tick};

/// Ticks of `show` in a second.
const SHOW: u64 = 120;

/// How many bytes of what it leaves a program may give to its host with each tick of `show`, on average.
const EACH: usize = 1 << 15;

/// A host without a clock, which keeps what a run says until it breaks off.
#[derive(Default)]
struct Breaks {
    finds: Option<Snapshot>,
    /// The tick of `show` before which it breaks off, and the one with which the run has begun, both counted over all runs.
    ends: u64,
    first: u64,
    begun: u64,
    /// Whether it does not break off, but ends.
    is_ended: bool,
    /// What comes in with which.
    lines: Vec<(u64, &'static str)>,
    /// The sources whose files the program reads, and whether the show has begun: then only those that it reads anew.
    reads: Vec<Peripheral>,
    is_playing: bool,
    has_read: Vec<String>,
    /// Another version, and from which tick of `show` on it is there.
    changes: Option<(u64, String)>,
    /// How late the computer is there with which tick of `show`, and from which one on the screen shows how many pictures a
    /// second.
    hangs: &'static [(u64, Duration)],
    screens: &'static [(u64, &'static str)],
    is_over: bool,
    left: Option<Snapshot>,
    /// How much came at once, each time.
    snaps: Vec<usize>,
    notes: Vec<usize>,
    sent: Vec<Sent>,
    /// Behind each message how many had gone out and what was left then, where that is of interest.
    behind: Option<Vec<(usize, Option<Snapshot>)>>,
    /// The data folder, into which nothing comes that was saved: its disk is slow.
    files: Vec<kept::File>,
    forgets: Vec<String>,
}

impl Host for Breaks {
    fn begins(&mut self, _: &[Finding]) {}

    fn kept(&mut self) -> Vec<kept::File> {
        self.files.clone()
    }

    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        self.finds.take().map(Ok)
    }

    fn goes_on(&mut self, _: &[String], at: Duration) {
        self.first = (at.as_secs_f64() * SHOW as f64 - 1e-6).ceil() as u64;
    }

    fn forgets(&mut self, island: &str, why: &str) {
        self.forgets.push(format!("{island}: {why}"));
    }

    fn keeps_snapshots(&self) -> bool {
        !self.is_over
    }

    fn snaps(&mut self, snapshot: Option<Snapshot>) {
        self.snaps
            .extend(snapshot.as_ref().map(|of| of.state.len()));
        self.left = snapshot;
    }

    fn notes(&mut self, tick: Vec<u8>) {
        self.notes.push(tick.len());
        let left = self.left.as_mut().expect("it comes behind a snapshot");
        left.journal.push(tick);
    }

    fn loads(&mut self, sources: &[Peripheral]) {
        let is_anew = |one: &Peripheral| sources.iter().any(|of| of.name == one.name);
        self.reads.retain(|of| !self.is_playing && !is_anew(of));
        self.reads.extend_from_slice(sources);
    }

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        let stands = |of: &Peripheral| match of.kind {
            "File" => Some(Incoming::File(of.name.clone(), contents(of)?)),
            _ => {
                let medium = Medium::sound((60 * SECOND) as i64, Arc::new(Nothing));
                Some(Incoming::Medium(of.name.clone(), Some(medium)))
            }
        };
        Some(self.reads.iter().filter_map(stands).collect())
    }

    fn opens(&mut self, devices: &[Peripheral]) {
        self.is_playing = true;
        self.reads = devices.to_vec();
    }

    /// The program has read what stands in the file that its source names now.
    fn reads(&mut self, source: &str, read: &Contents, fails: Result<(), Unreadable>) {
        let of = self.reads.iter().find(|of| of.name == source).unwrap();
        assert_eq!(read.bytes, contents(of).unwrap().bytes, "{source}");
        assert_eq!(fails.is_ok(), read.bytes.is_ok(), "{source}");
        self.has_read.push(source.to_string());
    }

    fn is_late(&mut self, k: u64) -> Duration {
        let now = self.first + k;
        let hangs = self.hangs.iter().find(|of| of.0 == now);
        hangs.map_or(Duration::ZERO, |of| of.1)
    }

    fn shows(&mut self, _: &str) -> Option<String> {
        let now = self.first + self.begun;
        let shows = self.screens.iter().rev().find(|of| of.0 < now);
        shows.map(|of| of.1.to_string())
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.begun = k + 1;
        let now = self.first + k;
        let is_over = now >= self.ends;
        self.is_over = is_over && !self.is_ended;
        let come = self.lines.iter().filter(|(of, _)| *of == now);
        let come = come.map(|(_, line)| Incoming::Line(line.to_string()));
        (!is_over).then(|| come.collect())
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
    }

    fn hears(&mut self, _: &str, ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        let first = ticks.at / 1000;
        let sample = |k: usize| ((first + k as i128) % 997) as f32 / 997.0;
        Some((0..ticks.count).map(|k| [sample(k), 0.0]).collect())
    }

    fn sends(&mut self, sent: Vec<Sent>) {
        self.sent.extend(sent);
        if let Some(behind) = &mut self.behind {
            behind.push((self.sent.len(), self.left.clone()));
        }
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    fn changes(&mut self) -> Option<New> {
        let now = self.first + self.begun;
        let (_, text) = self.changes.take_if(|of| of.0 <= now)?;
        let confirm = false;
        Some(New { text, confirm })
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        let is_there = matches!(change, Change::Swapped { .. });
        assert!(is_there, "{change:?} {findings:?}");
    }
}

/// What stands in the file of a `File`; none where it is not there.
fn contents(of: &Peripheral) -> Option<Contents> {
    let bytes = match &*of.options[":file"] {
        "\"a.json\"" => Ok(b"0.25".to_vec()),
        "\"b.json\"" => Ok(b"0.75".to_vec()),
        "\"c.json\"" => Err("it cannot be read".to_string()),
        _ => return None,
    };
    let (before, is_whole) = (None, true);
    Some(Contents {
        bytes,
        before,
        is_whole,
    })
}

/// Performs a program until it breaks off before this tick of `show`, behind what is left of the run before.
fn until(text: &str, lines: &[(u64, &'static str)], ends: u64, before: Option<Snapshot>) -> Breaks {
    performed(
        text,
        Breaks {
            finds: before,
            ends,
            lines: lines.to_vec(),
            ..Breaks::default()
        },
    )
}

/// The same until it ends.
fn ended(text: &str, lines: &[(u64, &'static str)], ends: u64, before: Option<Snapshot>) -> Breaks {
    performed(
        text,
        Breaks {
            finds: before,
            ends,
            is_ended: true,
            lines: lines.to_vec(),
            ..Breaks::default()
        },
    )
}

fn performed(text: &str, mut host: Breaks) -> Breaks {
    let size = Size::Of(4, 2);
    let outcome = play(&Program { text, size }, None, &mut host);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}\n{outcome:?}"
    );
    host
}

/// What the island `a` has sent, in its order.
fn sent(of: &[&Breaks]) -> Vec<String> {
    let all = of.iter().flat_map(|of| &of.sent);
    let of_it = all.filter(|sent| sent.island == "a");
    of_it.map(|sent| format!("{:?}", sent.message)).collect()
}

/// How the island stands at the end; before that stands which run it is, with other numbers.
fn state(of: &Breaks) -> &[u8] {
    &of.left.as_ref().unwrap().state[64..]
}

/// A program with an island that counts its ticks as `t`, holds so many numbers, and sends what these bindings give under
/// the name `x`.
fn program(before: &str, many: usize, bindings: &str) -> String {
    format!(
        "{before}\n\
         (OscOut q :address \"127.0.0.1\" :port 9)\n\
         (defisland a :tick 240 :resume true\n\
         \u{20} (let [t (+ (prev t 0) 1)\n\
         \u{20}       all (prev all (range {many}))\n\
         \u{20}       id (if (= t 100) (new-id) (prev id (id-of 0 \"a\")))\n\
         \u{20}       {bindings}]\n\
         \u{20}   (send (osc \"/a\" t x (count all)) -> q)))\n\
         1"
    )
}

/// What is declared for an island, what it reads, and what comes in with which tick of `show`.
type Reads = (&'static str, &'static str, &'static [(u64, &'static str)]);

/// What an island reads from outside.
const READS: [Reads; 10] = [
    (
        "(OscIn s :port 9000 :out [(x Float :init 0.5) (ev (Events Float))])",
        "(+ (port s x) (sum (for-each [e (port s ev)] e)))",
        &[
            (3, "s x 0.25"),
            (40, "s x 0.75"),
            (40, "s ev 3.0"),
            (40, "s ev 0.125"),
            (77, "s ev 1.5"),
        ],
    ),
    (
        "(OscIn s :port 9000 :out [(x Float :init 0.5)])",
        "(+ (seconds (age s)) (if (ok? s) 1.0 0.0))",
        &[(9, "s x 0.25"), (50, "s x 0.25")],
    ),
    (
        "(defisland b :tick 100 :out [(v Int :init 0) (e (Events Int))]\n\
         \u{20} (let [n (+ (prev n 0) 1)] (send n -> v) (when (= (mod n 3) 0) (send n -> e))))",
        "(float (+ (port b v) (sum (for-each [e (port b e)] e))))",
        &[],
    ),
    (
        "",
        "(+ (float wall-clock.time.second) (random 1))",
        &[
            (0, "wall-clock 2026-12-24T18:29:59.6+01:00"),
            (60, "wall-clock 2026-12-24T18:30:20+01:00"),
        ],
    ),
    (
        "(Stored y :type Int :else 5)\n(defisland c :tick 60 (Save y (+ (stored y) 2)))",
        "(float (stored y))",
        &[],
    ),
    (
        "(defenum Scene (Calm) (Storm (much Float)))\n\
         (Control scene :default (Calm))\n\
         (Cues Evening (Cue 1 :set {scene (Storm 0.5)} :fade 0.3))",
        "(xfade (control scene) ((Calm) 0.25) ((Storm much) (+ 1.0 much)))",
        &[(30, "(Go Evening)")],
    ),
    (
        "(Control w :default 0.0 :range [0 1] :slew 0.2)\n(Trigger flash)",
        "(+ (control w) (if (fired? flash) 1.0 0.0))",
        &[(4, "w 1.0"), (20, "flash"), (80, "w 0.0")],
    ),
    ("(AudioIn mic)", "(port mic level)", &[]),
    // A vector that stands beside one that is computed anew.
    (
        "",
        "(let [v (prev v (vec3 1.0 2.0 3.0)) w (vec3 (float t) 0.0 0.0) u (prev w v)] (+ v.y u.x))",
        &[],
    ),
    (
        "(Keyboard k)",
        "(+ (float (count (port k held))) (float (count (port k released))))",
        &[(5, "k held [\"a\" \"b\"]"), (60, "k held (list String)")],
    ),
];

/// STORE-22, STORE-23, STORE-27: what an island has read since the last snapshot is known, and with it the island goes on as if
/// the engine had not broken off, whenever that was. What it had sent is not sent once more.
#[test]
fn an_island_goes_on_with_the_tick_behind_the_last() {
    for (before, reads, lines) in READS {
        // What comes from outside the island begins anew with a start, and so it looks there only before that.
        let bindings = format!("x (+ (prev x 0.0) (if (< t 190) {reads} 0.0))");
        let text = program(before, 20_000, &bindings);
        let whole = ended(&text, lines, 150, None);
        for ends in [96, 101, 120, 121, 122, 137] {
            let one = until(&text, lines, ends, None);
            assert_eq!(one.snaps.len(), 1 + usize::from(ends > SHOW), "{text}");
            assert_eq!(one.notes.len() as u64, ends - 1);
            let other = ended(&text, lines, 150, one.left.clone());
            assert_eq!(other.forgets, [""; 0]);
            assert_eq!(sent(&[&one, &other]), sent(&[&whole]), "{ends}\n{text}");
            assert!(state(&other) == state(&whole), "{ends}\n{text}");
        }
    }
}

/// STORE-22, STORE-27, LAG-24: so does one with a tick for each picture, however many of them the first output wants.
#[test]
fn an_island_that_counts_pictures_goes_on() {
    // What comes from outside the island begins anew with a start, and so it looks there only before that.
    for (rate, before) in [
        ("60", 45),
        ("50", 37),
        ("24", 18),
        ("59.94", 45),
        ("7.3", 5),
        ("144", 100),
    ] {
        let text = format!(
            "(Venue F (Output w :display 1 :rate {rate}))\n\
             (OscIn s :port 9000 :out [(x Float :init 0.5)])\n\
             (OscOut q :address \"127.0.0.1\" :port 9)\n\
             (defisland a :tick :display :resume true\n\
             \u{20} (let [t (+ (prev t 0) 1) x (+ (prev x 0.0) (if (< t {before}) (port s x) 0.0))]\n\
             \u{20}   (send (osc \"/a\" t x (seconds (time-true true)) (seconds tick-dt)) -> q)))\n\
             (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n\
             1"
        );
        let lines = [(3, "s x 0.25"), (40, "s x 0.75")];
        let whole = ended(&text, &lines, 150, None);
        assert!(sent(&[&whole]).len() > 8);
        for ends in [96, 101, 120, 121, 122, 137] {
            let one = until(&text, &lines, ends, None);
            let other = ended(&text, &lines, 150, one.left.clone());
            assert_eq!(other.forgets, [""; 0]);
            // The run counts from the first tick of `main` on, so its end lies up to a tick of each of the two elsewhere.
            let (all, both) = (sent(&[&whole]), sent(&[&one, &other]));
            assert!(all.len().abs_diff(both.len()) <= 2, "{ends}\n{text}");
            assert!(all.iter().zip(&both).all(|(a, b)| a == b), "{ends}\n{text}");
            if all.len() == both.len() {
                assert!(state(&other) == state(&whole), "{ends}\n{text}");
            }
        }
    }
}

/// STORE-22, LAG-26: and behind a version that wants another number of pictures it goes on with their ticks.
#[test]
fn an_island_goes_on_behind_another_rate() {
    let program = |rate: &str, more: &str| {
        format!(
            "(Venue F (Output w :display 1 :rate {rate}))\n\
             (OscOut q :address \"127.0.0.1\" :port 9)\n\
             (defisland a :tick :display :resume true\n\
             \u{20} (let [t (+ (prev t 0) 1)]\n\
             \u{20}   (send (osc \"/a\" t (seconds now) (seconds tick-dt)) -> q)))\n\
             (output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n\
             {more}"
        )
    };
    for (one, other) in [
        ("60", "60"),
        ("30", "60"),
        ("60", "30"),
        ("50", "24"),
        ("59.94", "144"),
        ("7.3", "100"),
    ] {
        let (one, other) = (program(one, "1"), program(other, "2"));
        for (at, ends) in [(60, 62), (60, 200), (61, 200), (75, 100), (75, 199)] {
            let changes = |ends| Breaks {
                ends,
                changes: Some((at, other.clone())),
                ..Breaks::default()
            };
            let whole = performed(&one, changes(260));
            let first = performed(&one, changes(ends));
            let then = until(&other, &[], 260, first.left.clone());
            assert_eq!(then.forgets, [""; 0]);
            let (all, both) = (sent(&[&whole]), sent(&[&first, &then]));
            assert!(
                all.len().abs_diff(both.len()) <= 2,
                "{at} {ends}\n{one}\n{other}"
            );
            assert!(
                all.iter().zip(&both).all(|(a, b)| a == b),
                "{at} {ends}\n{one}\n{other}"
            );
        }
    }
}

/// STORE-22, LAG-05, LAG-21, LAG-26: and behind a computer that hung, and a screen that showed another number of pictures.
#[test]
fn an_island_goes_on_behind_a_hang() {
    const HANGS: &[(u64, Duration)] = &[
        (21, Duration::from_millis(700)),
        (113, Duration::from_millis(210)),
        (145, Duration::from_millis(30)),
        (160, Duration::from_secs(2)),
    ];
    let screens = &[
        (12, "144"),
        (108, "59.94"),
        (120, "75"),
        (170, "30"),
        (450, "60"),
    ];
    let of = |ends| Breaks {
        ends,
        hangs: HANGS,
        screens,
        ..Breaks::default()
    };
    for (head, many) in [
        (":tick 240", 20_000),
        (":tick :display", 20_000),
        (":tick :display", 2),
        (":tick 100 :max-catchup 0", 20_000),
        (":tick (block 4 :of 480)", 20_000),
    ] {
        let text = program(
            "(Venue F (Output w :display 1))",
            many,
            "x (seconds (time-true true))",
        );
        let text = text.replace(":tick 240", head) + "\n";
        let text = text.replace(
            "\n1\n",
            "\n(output w (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n1",
        );
        let whole = performed(&text, of(600));
        for ends in [
            13, 19, 106, 107, 110, 140, 142, 150, 156, 401, 440, 452, 520,
        ] {
            let one = performed(&text, of(ends));
            // Whoever begins again knows its screen.
            let other = Breaks {
                finds: one.left.clone(),
                first: ends,
                ..of(600)
            };
            let other = performed(&text, other);
            assert_eq!(other.forgets, [""; 0]);
            let (all, both) = (sent(&[&whole]), sent(&[&one, &other]));
            assert!(all.len().abs_diff(both.len()) <= 2, "{ends}\n{text}");
            for (a, b) in all.iter().zip(&both) {
                assert_eq!(a, b, "{ends}\n{text}");
            }
        }
    }
}

/// STORE-22, STORE-29, FILE-40, FILE-47: where an island goes on before `main` can, the wall clock and what stands in a file are
/// there for it, too. Where the program has changed since, it is as if that had been a change while it plays.
#[test]
fn an_island_that_is_ahead_reads_what_comes_from_outside() {
    let before = "(File f :file \"a.json\" :type Float :else 5.0)";
    let lines = [
        (0, "wall-clock 2026-12-24T18:29:59.6+01:00"),
        (60, "wall-clock 2026-12-24T18:30:20+01:00"),
    ];
    for many in [1, 20_000] {
        let text = program(
            before,
            many,
            "x (+ (float wall-clock.time.second) (file f))",
        );
        let of = |file: &str| text.replace("a.json", file);
        let further = before
            .replace("File f", "File g")
            .replace("a.json", "b.json");
        let further = format!("{further}\n{text}");
        let watched = text.replace(":else", ":watch true :else");
        for ends in [1, 2, 3, 59, 61, 62, 97] {
            let one = until(&text, &lines, ends, None);
            let others = [
                &of("b.json"),
                &of("c.json"),
                &of("d.json"),
                &further,
                &watched,
                &text,
            ];
            for then in others {
                // The next tick of `main`.
                let now = ends.next_multiple_of(2);
                let whole = Breaks {
                    ends: 110,
                    lines: lines.to_vec(),
                    changes: (*then != text).then_some((now, then.clone())),
                    ..Breaks::default()
                };
                let whole = performed(&text, whole);
                let other = until(then, &lines, 110, one.left.clone());
                assert_eq!(other.forgets, [""; 0]);
                assert_eq!(sent(&[&one, &other]), sent(&[&whole]), "{ends}\n{then}");
                // Once each, and nothing of a file that no source names any more.
                let is_there = then.contains("c.json") || !then.contains("d.json");
                let read =
                    ["f", "g"].map(|of| other.has_read.iter().filter(|one| *one == of).count());
                assert_eq!(
                    read,
                    [is_there.into(), then.contains("File g").into()],
                    "{ends}\n{then}"
                );
            }
        }
    }
}

/// STORE-22, STORE-27: whatever has gone out when the engine is ended does not go out once more, from the first message of a
/// run on.
#[test]
fn what_has_gone_out_belongs_to_what_is_left() {
    // Behind an even one: a start computes at least up to the next tick of `main`.
    for (many, ends) in [(1, 12), (20_000, 6)] {
        let text = program("", many, "x (+ (prev x 0) t)");
        let performs = |finds| {
            let behind = Some(Vec::new());
            let host = Breaks {
                finds,
                ends,
                behind,
                ..Breaks::default()
            };
            let mut one = performed(&text, host);
            (sent(&[&one]), one.behind.take().unwrap())
        };
        let (all, first) = performs(None);
        for (gone, left) in first {
            let (then, second) = performs(left);
            assert_eq!([&all[..gone], &then].concat(), all, "{gone} {many}");
            for (more, left) in second {
                let gone = gone + more;
                let (then, _) = performs(left);
                assert_eq!([&all[..gone], &then].concat(), all, "{gone} {many}");
            }
        }
    }
}

/// STORE-23, STORE-28: what a tick has saved is there again with the tick that follows, though it had not come into its file:
/// with a small state and with a large one, whoever has saved it.
#[test]
fn what_was_saved_last_belongs_to_the_last_tick() {
    let before = "(Stored z :type Int :else 0)\n(Stored y :type (List Int) :else [])\n\
        (defisland c :tick 60 (let [n (stored y)] (when (< (count n) 40) (Save y (flatten [n [(count n)]])))))";
    let bindings = "x (stored z)\n        _ (Save z (+ x 1))\n        y (if (= t 230) (count (stored y)) (prev y 0))";
    for many in [1, 20_000] {
        let text = program(before, many, bindings).replace("(count all)", "(+ y (count all))");
        let whole = until(&text, &[], 260, None);
        for ends in [1, 2, 97, 121, 200, 243] {
            let one = until(&text, &[], ends, None);
            let other = until(&text, &[], 260, one.left.clone());
            assert_eq!(sent(&[&one, &other]), sent(&[&whole]), "{ends} {many}");
        }
    }
}

/// SWAP-01, STORE-29: behind another version the same holds, and whatever was said of the ticks before it.
#[test]
fn a_new_version_goes_on_with_the_tick_behind_the_last() {
    let of = |step: usize| program("", 20_000, &format!("x (+ (prev x 0) {step})"));
    let performs = |ends, before| Breaks {
        finds: before,
        ends,
        changes: Some((60, of(3))),
        ..Breaks::default()
    };
    let whole = performed(&of(1), performs(200, None));
    for ends in [63, 64, 100, 182, 190] {
        let one = performed(&of(1), performs(ends, None));
        assert!(one.changes.is_none(), "{ends}");
        assert_eq!(one.snaps.len(), 2 + usize::from(ends > 181), "{ends}");
        let other = until(&of(3), &[], 200, one.left.clone());
        assert_eq!(sent(&[&one, &other]), sent(&[&whole]), "{ends}");
    }
}

/// STORE-22: where something is missing of what was said, what stands before it holds; and what no engine could have said is
/// no reason to begin anew.
#[test]
fn what_is_missing_is_computed_anew() {
    let text = program("", 20_000, "x (+ (prev x 0) t)");
    let whole = sent(&[&until(&text, &[], 110, None)]);
    let left = until(&text, &[], 100, None).left.unwrap();
    let goes_on = |change: &dyn Fn(&mut Vec<Vec<u8>>)| {
        let mut left = left.clone();
        change(&mut left.journal);
        let other = until(&text, &[], 110, Some(left));
        assert_eq!(other.forgets, [""; 0]);
        let sent = sent(&[&other]);
        assert_eq!(sent, whole[whole.len() - sent.len()..]);
        110 - sent.len() / 2
    };
    assert_eq!(goes_on(&|_| {}), 100);
    assert_eq!(goes_on(&|ticks| ticks.truncate(41)), 42);
    assert_eq!(goes_on(&|ticks| drop(ticks.remove(41))), 42);
    // Its rows are of an island that is not there.
    let end = left.journal[41].len();
    assert_eq!(goes_on(&|ticks| ticks[41][end - 12..].fill(7)), 1);
    assert_eq!(goes_on(&|ticks| ticks[41].truncate(3)), 1);
}

/// What stands in a file in which nobody looks.
#[derive(Debug)]
struct Nothing;

impl Inside for Nothing {}

/// An island that reads so much, or what stands in the file of a sound, leaves how it stands now and then, and nothing
/// between.
#[test]
fn what_is_too_much_is_not_said() {
    let hears = "(Sound k :file \"a.wav\")";
    let hears = program(hears, 20_000, "x (seconds (duration k))");
    let one = Breaks {
        ends: 100,
        ..Breaks::default()
    };
    let one = performed(&hears, one);
    assert!(one.snaps.len() > 100 / 5, "{:?}", one.snaps);
    assert_eq!(one.notes, [0; 0]);
    let gives = "(defisland b :tick 120 :out [(v (List Int) :init (list Int))]\n\
        \u{20} (let [n (+ (prev n 0) 1)] (send (for-each [k (range 20000)] (+ k n)) -> v)))";
    let much = program(gives, 20_000, "x (count (port b v))");
    let one = until(&much, &[], 120, None);
    let said = one.snaps.iter().chain(&one.notes).sum::<usize>();
    let largest = *one.snaps.iter().max().unwrap();
    assert!(said < 120 * EACH + 4 * largest, "{said}");
    assert!(one.snaps.len() > 5, "{:?}", one.snaps);
    let other = until(&much, &[], 130, one.left.clone());
    let sent = sent(&[&other]);
    assert!(sent.len() < 2 * 10 + 20 && other.forgets.is_empty());
}

/// STORE-24, STORE-27, STORE-28: whenever the engine is ended, its next start goes on where it was, as far as the disk came
/// along, and what a tick had saved belongs to that tick.
#[test]
fn an_engine_that_is_ended_goes_on() {
    let hears = UdpSocket::bind("127.0.0.1:0").unwrap();
    hears
        .set_read_timeout(Some(Duration::from_secs(60)))
        .unwrap();
    let folder = std::env::temp_dir().join(format!("fugator-{}-crashing", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let bindings = "x (+ (stored z) 1)\n        _ (Save z x)";
    let text = program("(Stored z :type Int :else 0)", 100_000, bindings);
    let port = format!(":port {}", hears.local_addr().unwrap().port());
    let text = text
        .replace(":port 9", &port)
        .replace(":tick 240", ":tick 60");
    let show = folder.join("a.fuga");
    fs::write(&show, text).unwrap();
    // What it sends: how many ticks it has computed, and how often it has saved. None where nothing is there within a minute,
    // or at once.
    let next = || {
        let mut packet = [0; 64];
        let many = hears.recv(&mut packet).ok()?;
        assert!(packet.starts_with(b"/a\0\0,iii\0\0\0\0"), "{packet:?}");
        let (numbers, _) = packet[12..many].as_chunks::<4>();
        let [ticks, saved] = [0, 1].map(|of| i32::from_be_bytes(numbers[of]));
        assert_eq!(ticks, saved);
        Some(ticks)
    };
    let mut last = 0;
    for _ in 0..3 {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        command.arg("play").arg(&show).args(["--size", "4x2"]);
        let command = command.stdin(Stdio::piped()).stdout(Stdio::null());
        let mut child = command.stderr(Stdio::null()).spawn().unwrap();
        let begins = next().unwrap();
        // A machine that has much else to do lets a tick or two go out before their journal is written.
        assert!(begins.abs_diff(last + 1) < 20, "{begins} {last}");
        for _ in 0..80 {
            last = next().unwrap();
        }
        child.kill().unwrap();
        child.wait().unwrap();
        hears.set_nonblocking(true).unwrap();
        last = std::iter::from_fn(next).last().unwrap_or(last);
        hears.set_nonblocking(false).unwrap();
    }
    fs::remove_dir_all(folder).unwrap();
}
