//! What an island with `:resume true` leaves to the next start of its program (STORE-22 to STORE-24, STORE-29 to
//! STORE-31), as it lies on the disk. What a program gives is not stated here (AGENTS.md rule 30): performances one after
//! the other are held against one rehearsal in which the host starts anew between them (ADR-0076), or against one that
//! did not stop.

#[path = "shared/again.rs"]
mod again;

use std::fs;
use std::io::{BufRead, BufReader};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use again::again_if_late;

use fugator::command::{Changed, LOSS, Performance, Placed, State, Told, in_short, perform};
use fugator::files::Record;
use fugator::kept;
use fugator::play::{Change, Host, Incoming, New, Sent, Snapshot, play};
use fugator::project::{File, Project};
use fugator::typeface::{Face, Joined, Measures, Outline, Run, Typeface};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

const SIZE: Size = Size::Of(5, 3);

/// A host without a clock, which keeps what a run leaves.
#[derive(Default)]
struct Runs {
    finds: Option<Result<Snapshot, String>>,
    /// How often it was asked for that.
    asked: usize,
    confirms: bool,
    /// How many ticks of `main` the run has.
    ends: u64,
    /// The show time with which it begins, and the islands that go on.
    from: Option<(Vec<String>, Duration)>,
    ticks: Vec<Tick>,
    sent: Vec<Sent>,
    forgets: Vec<(String, String)>,
    /// The version that performs instead of the program, and why.
    stays: Option<(String, String)>,
    /// How many ticks of `show` had begun when something was left, and how much that was.
    snaps: Vec<(u64, Option<usize>)>,
    begun: u64,
    left: Option<Snapshot>,
    /// What lies in its data folder.
    files: Vec<kept::File>,
    font: Option<Face>,
    /// Another version, and with which tick of `main` it comes.
    changes: Option<(u64, New)>,
    /// After how many ticks of `main` it plays.
    swapped: Option<u64>,
}

impl Host for Runs {
    fn begins(&mut self, _: &[Finding]) {}

    fn font(&self) -> Option<Face> {
        self.font.clone()
    }

    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        self.asked += 1;
        self.finds.take()
    }

    fn kept(&mut self) -> Vec<kept::File> {
        self.files.clone()
    }

    fn keeps(&mut self, files: Vec<kept::File>) {
        for file in files {
            self.files.retain(|before| before.path != file.path);
            self.files.push(file);
        }
    }

    fn confirms(&self) -> bool {
        self.confirms
    }

    fn goes_on(&mut self, islands: &[String], at: Duration) {
        self.from = Some((islands.to_vec(), at));
    }

    fn stays_with(&mut self, text: &str, change: Change<'_>, _: &[Finding]) {
        self.stays = Some((text.to_string(), format!("{change:?}")));
    }

    fn forgets(&mut self, island: &str, why: &str) {
        self.forgets.push((island.to_string(), why.to_string()));
    }

    fn keeps_snapshots(&self) -> bool {
        true
    }

    fn snaps(&mut self, snapshot: Option<Snapshot>) {
        let many = snapshot.as_ref().map(|of| of.state.len());
        self.snaps.push((self.begun, many));
        self.left = snapshot;
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.begun = k + 1;
        (k < 2 * self.ends).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn sends(&mut self, sent: Vec<Sent>) {
        self.sent.extend(sent);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn changes(&mut self) -> Option<New> {
        // It comes with the first tick of `main` after it has been read.
        let begun = self.begun;
        let is_time = |of: &mut (u64, New)| begun == 2 * of.0;
        self.changes.take_if(is_time).map(|(_, new)| new)
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        match change {
            Change::Swapped { after } => self.swapped = Some(after),
            _ => panic!("{change:?}"),
        }
    }
}

/// Runs a program for so many ticks of `main` after a run that has left this.
fn runs(text: &str, size: Size, ticks: u64, before: Runs) -> (Runs, Outcome) {
    let mut host = Runs {
        finds: before.left.map(Ok),
        files: before.files,
        confirms: before.confirms,
        font: before.font,
        changes: before.changes,
        ends: ticks,
        ..Runs::default()
    };
    let outcome = play(&Program { text, size }, None, &mut host);
    (host, outcome)
}

/// Programs of which an island goes on: what stands before it, the type of what it sends with what stands there before,
/// and what it sends, where `t` counts its ticks. Together they hold whatever a cell can.
const HOLD: [(&str, &str, &str, &str); 24] = [
    ("", "Float", "0.0", "x (+ (* 1.1 (prev x -0.0)) 0.1)"),
    ("", "Bool", "false", "x (debounce (< (mod t 5) 2) 0.02)"),
    (
        "",
        "(List String)",
        "[]",
        "x (take-last (flatten [(prev x [\"a\\n\"]) [(str t \"ü\")]]) 5)",
    ),
    (
        "(defrecord Werk (name String) (teile (List Werk)))",
        "Werk",
        "(Werk :name \"a\" :teile [])",
        "x (Werk :name (str t) :teile (if (= (mod t 6) 0) [] [(prev x (Werk :name \"b\" :teile []))]))",
    ),
    (
        "(defenum Fall (Kein) (Wort Keyword Int) (Mehr (List Fall)))",
        "Fall",
        "(Kein)",
        "x (match (prev x (Kein)) ((Kein) (Wort :a t)) ((Wort _ k) (Mehr [(Wort :b k) (Kein)])) ((Mehr _) (Kein)))",
    ),
    (
        "",
        "(Map String (Pair Int IVec3))",
        "{}",
        "neu {\"b\" (pair t (ivec3 t 1 -1)) \"a\" (pair 0 (ivec3 0 0 0))}\n\
         \u{20}     x (if (= (mod t 5) 0) (prev x neu) neu)",
    ),
    (
        "",
        "(List Int)",
        "[]",
        "x (for-each [k (if (< (mod t 5) 2) [1 2] [2 3 1]) :key k] (let [n (+ (prev n 0) k)] n))",
    ),
    (
        "",
        "(List Float)",
        "[]",
        "ks (if (< (mod t 5) 2) [1 2] [2])\n\
         \u{20}     x (for-each [r (retain ks :key (fn [k] k) :for 0.03)] (+ r.weight (float r.value)))",
    ),
    (
        "",
        "Int",
        "0",
        "x (reset-when (= (mod t 4) 0) (let [n (+ (prev n 0) t)] n))",
    ),
    (
        "",
        "Int",
        "0",
        "x (every-when (= (mod t 3) 0) (let [n (+ (prev n 0) t)] n))",
    ),
    (
        "(defenum Seite (Links) (Rechts Float))",
        "Float",
        "0.0",
        "seite (if (< (mod t 7) 4) (Links) (Rechts (float t)))\n\
         \u{20}     x (xfade seite :time 0.06 ((Links) 0.0) ((Rechts k) k))",
    ),
    (
        "(defenum Z (Zu) (Auf Float))",
        "Float",
        "0.0",
        "z (states (Auf 3.0)\n\
         \u{20}       ((Auf _) (to (Zu) :when (= (mod t 5) 2)))\n\
         \u{20}       ((Zu) (to (Auf (float t)) :when (= (mod t 5) 0))))\n\
         \u{20}     x (match z ((Zu) -1.0) ((Auf k) k))",
    ),
    (
        "",
        "Float",
        "0.0",
        "x (+ (delay (float t) 0.04) (smooth (float (mod t 5)) 0.1))",
    ),
    ("", "(List Int)", "[]", "x (history t :depth 3)"),
    (
        "",
        "(List Float)",
        "[]",
        "x [(random 1) (noise2 (vec2 (random 2) 0.5)) (if (pulse-every 3) 1.0 0.0)]",
    ),
    (
        "",
        "Float",
        "0.0",
        "x (+ (cycle now (seconds 0.05)) (seconds tick-dt))",
    ),
    (
        "(Timeline uhr (Loop 0.0 0.075))",
        "Float",
        "0.0",
        "x (seconds (playhead uhr))",
    ),
    (
        "(defrecord Wert (t Duration) (v Float))",
        "(Option Wert)",
        "(None)",
        "bahn (anim [(Wert :t (seconds 1) :v (float t))])\n\
         \u{20}     x (anim-at (prev bahn (anim (list Wert))) (seconds 1))",
    ),
    (
        "",
        "Int",
        "0",
        "ps (append (prev ps (pool Int :capacity 3 :domain :cpu)) (if (= (mod t 5) 0) (list Int) [t]))\n\
         \u{20}     x (sum (for-each [p ps] p))",
    ),
    (
        "",
        "Bool",
        "false",
        "mein (reset-when (= t 6) (new-id))\n\
         \u{20}     x (= mein (prev mein mein))",
    ),
    (
        "(Stored zahl :type Int :else 0)",
        "Int",
        "0",
        "_ (sequence (wait 0.03) (stay (nothing) :until (= (mod t 4) 0)) (when true (Save zahl t)))\n\
         \u{20}     x (stored zahl)",
    ),
    (
        "(defop zaehlt [(n Int)] -> Int (let [m (+ (prev m 0) n)] m))",
        "Int",
        "0",
        "x (- (* (zaehlt t) (zaehlt 2)) (zaehlt 3))",
    ),
    (
        "",
        "Float",
        "0.0",
        "kurve (curve [(vec2 0.0 0.0) (vec2 1.0 (float t))])\n\
         \u{20}     x (length-of (prev kurve kurve))",
    ),
    (
        "",
        "Vec2",
        "(vec2 0.0 0.0)",
        "x (if (changed? (/ t 3)) (vec2 (float t) (/ 1.0 (- (float t) 7.0))) (prev x (vec2 0.0 0.0)))",
    ),
];

/// A program of these parts, which shows what its island sends.
fn holds([before, of, start, sends]: [&str; 4]) -> String {
    format!(
        "{before}\n(defisland a :tick 60 :resume true :out [(o {of} :init {start})]\n\
         \u{20} (let [t (+ (prev t 0) 1)\n      {sends}]\n    (send x -> o)))\n(port a o)"
    )
}

/// STORE-23: an island goes on as if it had not stopped, whatever it holds. In the first tick after a start `main` does
/// not have what comes of it yet, and with that this says nothing.
#[test]
fn an_island_goes_on_as_if_it_had_not_stopped() {
    let mut moves = 0;
    for (before, of, start, sends) in HOLD {
        let text = &holds([before, of, start, sends]);
        let (whole, outcome) = runs(text, SIZE, 18, Runs::default());
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{outcome:?}\n{text}"
        );
        moves += usize::from(whole.ticks[2..].iter().any(|of| *of != whole.ticks[2]));
        let (mut before, mut done) = (Runs::default(), 0);
        for ticks in [4, 9, 5] {
            let (run, _) = runs(text, SIZE, ticks, before);
            assert_eq!(run.forgets, [], "{text}");
            let now = &whole.ticks[done..][..ticks as usize];
            assert_eq!(run.ticks[1..], now[1..], "{text}");
            done += now.len();
            before = run;
        }
    }
    // Else it would be of little use.
    assert!(moves + 2 >= HOLD.len(), "{moves}");
}

/// The program with an island that counts, whose cell has this name, and sends so much for each; and what stands behind it.
fn counts(name: &str, times: usize, behind: &str) -> String {
    format!(
        "(defisland a :tick 60 :resume true :out [(o Int :init 0)]\n\
         \u{20} (let [{name} (+ (prev {name} 0) 1)] (send (* {times} {name}) -> o)))\n\
         [(port a o) (let [m (+ (prev m 0) 1)] m)]{behind}"
    )
}

/// The ticks of a rehearsal in which the host starts anew after each so many ticks with the next text.
fn rehearsed(texts: &[&str], ticks: usize, confirm: &str) -> Vec<Tick> {
    rehearsed_with_findings(texts, ticks, confirm).0
}

/// The same, with what is found in all of it.
fn rehearsed_with_findings(
    texts: &[&str],
    ticks: usize,
    confirm: &str,
) -> (Vec<Tick>, Vec<Finding>) {
    let mut block = texts[0].to_string();
    for (k, text) in texts.iter().enumerate().skip(1) {
        block += &format!("\n;; === restart {}{confirm}\n{text}", k * ticks);
    }
    let program = Program {
        text: &block,
        size: SIZE,
    };
    match run(&program, &Recording::ticks(texts.len() * ticks)) {
        Outcome::Values { ticks, findings } => (ticks, findings),
        outcome => panic!("{outcome:?}\n{block}"),
    }
}

/// STORE-29 to STORE-31: a program that has changed since goes on, too, where it has a place for what was left, or where
/// that may get lost. Else the version before goes on, and it is told why.
#[test]
fn a_changed_program_goes_on_or_the_one_before_does() {
    let first = &counts("n", 1, "");
    let cases = [
        // Another sentence, another island beside it, none that goes on any more, and none at all.
        (counts("n", 10, ""), true),
        (
            counts("n", 1, "\n(defisland b :tick 30 :resume true (prev 1 0))"),
            true,
        ),
        (first.replace(" :resume true", ""), true),
        (counts("m", 1, ""), false),
        ("7".to_string(), false),
    ];
    for (second, has_a_place) in &cases {
        for confirms in [false, true] {
            let confirm = if confirms { " confirm" } else { "" };
            let texts = [first.as_str(), second, second];
            let (mut ticks, mut before) = (Vec::new(), Runs::default());
            for text in texts {
                before.confirms = confirms;
                let (mut run, outcome) = runs(text, SIZE, 5, before);
                assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
                ticks.append(&mut run.ticks);
                let is_kept = !confirms && !has_a_place && text != first;
                assert_eq!(run.stays.is_some(), is_kept, "{text}");
                if let Some((stays, why)) = &run.stays {
                    assert_eq!((stays, why.as_str()), (first, "Loses"));
                }
                before = run;
            }
            assert_eq!(ticks, rehearsed(&texts, 5, confirm), "{second}\n{confirm}");
        }
    }
}

/// SWAP-70, STORE-22, STORE-29: what has gone to another module while the program played goes on after the next start, and so
/// it does where it has gone there only since.
#[test]
fn what_has_wandered_to_another_module_goes_on() {
    let of = |module: &str| {
        format!(
            "(module haupt)\n(use {module})\n\
             (defisland a :tick 60 :resume true :out [(o Int :init 0)]\n\
             \u{20} (let [s (weiter (prev s (Stand :lage (Aus))) 1)]\n\
             \u{20}   (send (match s.lage ((An n) n) ((Aus) 0)) -> o)))\n\
             (port a o)\n;; ---\n(module {module})\n\
             (defrecord Stand (lage Lage))\n(defenum Lage (Aus) (An Int))\n\
             (defop weiter [(s Stand) (k Int)] -> Stand\n\
             \u{20} (let [n (+ (prev n 0) k)] (Stand :lage (match s.lage ((An m) (An (+ m n))) ((Aus) (An n))))))"
        )
    };
    let [first, second, third] = ["eins", "zwei", "drei"].map(of);
    let new = New {
        text: second.clone(),
        confirm: false,
    };
    let mut before = Runs {
        changes: Some((2, new)),
        ..Runs::default()
    };
    let (mut ticks, mut swapped) = (Vec::new(), None);
    for text in [&first, &second, &third, &third] {
        let (mut run, outcome) = runs(text, SIZE, 5, before);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        assert!(run.stays.is_none(), "{:?}", run.stays);
        ticks.append(&mut run.ticks);
        swapped = swapped.or(run.swapped);
        before = run;
    }
    let after = swapped.expect("the other version comes");
    let changed = format!("{first}\n;; === swap {after}\n{second}");
    let expected = rehearsed(&[&changed, &second, &third, &third], 5, "");
    assert_eq!(ticks, expected);
    assert_ne!(ticks.first(), ticks.last());
}

/// What the host is told of times counts from the begin of a run, also of the ticks before it that were still to compute.
#[test]
fn what_goes_out_goes_by_the_run() {
    let text = "(OscOut q :address \"127.0.0.1\" :port 9)\n\
                (defisland a :tick 240 :resume true\n\
                \u{20} (let [n (+ (prev n 0) 1)] (when (= (mod n 3) 0) (send (osc \"/a\" n) -> q))))\n1";
    let whole = runs(text, SIZE, 20, Runs::default()).0;
    let (mut before, mut done) = (Runs::default(), Vec::new());
    for ticks in [3, 10, 7] {
        let (run, _) = runs(text, SIZE, ticks, before);
        let from = run.from.as_ref().map_or(Duration::ZERO, |(_, at)| *at);
        done.extend(run.sent.iter().map(|of| (from + of.at, of.message.clone())));
        before = run;
    }
    let near = |a: Duration, b: Duration| a.abs_diff(b) < Duration::from_nanos(10);
    assert_eq!(whole.sent.len(), done.len());
    for (of, (at, message)) in whole.sent.iter().zip(&done) {
        assert!(near(of.at, *at) && of.message == *message, "{of:?} {at:?}");
    }
    assert!(!done.is_empty());
}

/// STORE-33: an island that begins anew has its first tick with the first of its clock from the start on. So it ticks with
/// one of the same clock that goes on, whatever clock that is.
#[test]
fn one_that_begins_anew_ticks_with_one_that_goes_on() {
    for clock in [
        "60",
        "20",
        "1",
        "144",
        "(block 512 :of 48000)",
        "(block 512 :of 44100)",
    ] {
        let sends = ":out [(at_ Float :init -1.0)] (send (seconds now) -> at_)";
        let text = &format!(
            "(defisland a :tick {clock} :resume true {sends})\n(defisland b :tick {clock} {sends})\n\
             [(port a at_) (port b at_)]"
        );
        let first = runs(text, SIZE, 5, Runs::default()).0;
        let (next, outcome) = runs(text, SIZE, 70, first);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        let Some((islands, at)) = &next.from else {
            panic!("{clock}: {:?}", next.forgets)
        };
        assert_eq!(
            (&islands[..], next.forgets.len()),
            (&["a".to_string()][..], 0)
        );
        // The time of the show goes on where it was, with the next tick of `main` (STORE-23).
        assert!(
            at.abs_diff(Duration::from_secs(5) / 60) < Duration::from_nanos(10),
            "{at:?}"
        );
        let both = next.ticks.iter().map(|tick| match &tick.value {
            Some(Value::List(both)) => (&both[0], &both[1]),
            value => panic!("{value:?}"),
        });
        let both: Vec<(&Value, &Value)> = both.collect();
        let begun = both.iter().position(|(goes_on, begins)| goes_on == begins);
        assert!(begun.is_some(), "{clock}: {both:?}");
        for (k, (goes_on, begins)) in both.iter().enumerate() {
            let is_there = Some(k) >= begun;
            let expected = if is_there {
                goes_on
            } else {
                &&Value::Float(-1.0)
            };
            assert_eq!(begins, expected, "{clock}: {both:?}");
        }
    }
}

/// RASTER-16: a run in another size is no longer the same, and what no engine could have written is no state. Then the
/// islands begin anew, and it is told why.
#[test]
fn what_is_of_no_use_is_told() {
    let text = &counts("n", 1, "");
    let fresh = runs(text, SIZE, 5, Runs::default()).0;
    let begins_anew = |size: Size, left: Result<Snapshot, String>| {
        let mut host = Runs {
            finds: Some(left),
            ends: 5,
            ..Runs::default()
        };
        play(&Program { text, size }, None, &mut host);
        let told: Vec<_> = host.forgets.iter().map(|(island, _)| &**island).collect();
        assert_eq!((told, &host.from, host.asked), (vec!["a"], &None, 2));
        assert_eq!(host.ticks, fresh.ticks);
    };
    let left = fresh.left.clone().unwrap();
    begins_anew(Size::Of(7, 7), Ok(left.clone()));
    begins_anew(SIZE, Err("it is broken".to_string()));
    for end in 0..left.state.len() {
        let state = left.state[..end].to_vec();
        let left = Snapshot {
            state,
            ..left.clone()
        };
        begins_anew(SIZE, Ok(left));
    }
    let text = Arc::from("(not 1)");
    begins_anew(SIZE, Ok(Snapshot { text, ..left }));
}

/// A font of which no test wants to see a sign.
#[derive(Debug)]
struct Blank;

impl Typeface for Blank {
    fn number(&self) -> u64 {
        1
    }

    fn measures(&self) -> Measures {
        Measures {
            units: 10,
            above: 8,
            below: 2,
            next: 10,
        }
    }

    fn has(&self, _: &str) -> bool {
        true
    }

    fn joined(&self, run: &Run<'_>) -> Vec<Joined> {
        let joined = (0..run.signs.len()).map(|sign| Joined {
            picture: 0,
            sign,
            advance: 10,
            offset: [0; 2],
        });
        joined.collect()
    }

    fn missing(&self) -> (u32, i32) {
        (0, 10)
    }

    fn outline(&self, _: u32) -> Arc<Outline> {
        Arc::default()
    }
}

/// STORE-23: an island that holds a text which is set in the font of the host cannot go on, as that one is no state. It is
/// told once, and at the next start again; the other islands go on.
#[test]
fn an_island_that_cannot_be_kept_begins_anew() {
    let text = "(defisland a :tick 60 :resume true :out [(o Int :init 0)]\n\
                \u{20} (let [t (+ (prev t 0) 1)] (send t -> o)))\n\
                (defisland b :tick 60 :resume true :out [(o Bool :init false)]\n\
                \u{20} (let [t (+ (prev t 0) 1)\n\
                \u{20}       l (layout (str t) :size 10)]\n\
                \u{20}   (send (changed? l) -> o)))\n\
                (port a o)";
    let told = |font: Option<Face>| {
        let with = |left: Option<Snapshot>| Runs {
            font: font.clone(),
            left,
            ..Runs::default()
        };
        let first = runs(text, SIZE, 5, with(None)).0;
        let next = runs(text, SIZE, 5, with(first.left.clone())).0;
        let of = |host: &Runs| host.forgets.iter().map(|(name, _)| name.clone()).collect();
        let (of_first, of_next): (Vec<_>, Vec<_>) = (of(&first), of(&next));
        (of_first, of_next, next.from.unwrap().0)
    };
    let kept = (vec![], vec![], vec!["a".to_string(), "b".to_string()]);
    assert_eq!(told(None), kept);
    let b = vec!["b".to_string()];
    let again = [b.clone(), b.clone()].concat();
    let (first, next, goes_on) = told(Some(Face(Arc::new(Blank))));
    assert_eq!((first, goes_on), (b, vec!["a".to_string()]));
    assert_eq!(next, again);
}

/// What goes on is written down behind each tick as long as it is small. A large state takes its time, so that no tick has
/// much to do with it on average; at the end it stands there all the same.
#[test]
fn a_large_state_is_written_down_more_rarely() {
    let of = |many: usize| {
        format!(
            "(defisland a :tick 60 :resume true\n\
             \u{20} (let [n (+ (prev n 0) 1) xs (prev (for-each [k (range {many})] (+ k n)) (list Int))] (nothing)))\n1"
        )
    };
    let small = runs(&of(1), SIZE, 30, Runs::default()).0;
    assert_eq!(small.snaps.len(), 30 + 1);
    let large = runs(&of(50_000), SIZE, 30, Runs::default()).0;
    let many = large.snaps.iter().map(|(_, many)| many.unwrap());
    let largest = many.clone().max().unwrap();
    assert!(largest > 200_000, "{largest}");
    assert!(many.clone().sum::<usize>() < 60 * 40_000 + 2 * largest);
    assert_eq!(large.snaps.last().unwrap().0, 61);
    // Where nothing goes on that is told once.
    let none = runs(
        &of(1).replace(":resume true", ""),
        SIZE,
        30,
        Runs::default(),
    )
    .0;
    assert_eq!(none.snaps, [(1, None)]);
}

/// A new folder for one test, which goes with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("fugator-{}-resuming-{name}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Folder(folder)
    }

    /// Where that lies what its islands leave.
    fn left(&self) -> PathBuf {
        self.0.join(".fugator/snapshots/a.fuga")
    }

    fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let entries = fs::read_dir(self.left()).into_iter().flatten().flatten();
        let files = entries.map(|entry| (entry.path(), fs::read(entry.path()).unwrap()));
        let mut files: Vec<_> = files.collect();
        files.sort();
        files
    }

    fn project(&self, text: &str) -> Project {
        project(text).in_folder(&self.0)
    }

    fn performed(&self, text: &str, ticks: usize) -> Vec<Told> {
        performed(&self.project(text), ticks, [true, false], |_, _| {})
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// Performs a program for so many ticks, and gives what was told. With all of it `hears` can change the program.
fn performed(
    project: &Project,
    ticks: usize,
    writes_and_confirms: [bool; 2],
    hears: impl FnMut(&[Told], &Sender<Changed>),
) -> Vec<Told> {
    performed_in(SIZE, project, ticks, writes_and_confirms, hears)
}

/// The same with a picture of this size.
fn performed_in(
    size: Size,
    project: &Project,
    ticks: usize,
    [writes, confirm]: [bool; 2],
    mut hears: impl FnMut(&[Told], &Sender<Changed>),
) -> Vec<Told> {
    let (_send, lines) = channel();
    let (change, changes) = channel();
    let performance = Performance {
        size,
        keeps_up: false,
        ticks: Some(ticks),
        lines: &lines,
        writes,
        confirm,
        changes: Some(&changes),
    };
    let mut told = Vec::new();
    let mut hear = |of: Told| {
        again::hears(&of);
        told.push(of);
        hears(&told, &change);
        Ok(())
    };
    perform(project, &performance, None, in_short, None, &mut hear).unwrap();
    told
}

fn values(told: &[Told]) -> Vec<String> {
    let value = |of: &Told| match of {
        Told::Tick { shown, .. } => Some(shown.value.clone().unwrap_or_default()),
        _ => None,
    };
    told.iter().filter_map(value).collect()
}

/// The same of a rehearsal.
fn values_of(texts: &[&str], ticks: usize) -> Vec<String> {
    let ticks = rehearsed(texts, ticks, "").into_iter();
    ticks.map(|tick| in_short(&tick.value.unwrap())).collect()
}

/// The islands that went on, and why others did not.
fn goes_on(told: &[Told]) -> (Vec<&str>, Vec<&str>) {
    let on = told.iter().filter_map(|of| match of {
        Told::Resumed { island } => Some(&**island),
        _ => None,
    });
    let anew = told.iter().filter_map(|of| match of {
        Told::Missed { reason, .. } => Some(&**reason),
        _ => None,
    });
    (on.collect(), anew.collect())
}

/// STORE-24, STORE-26: what goes on lies on the disk beside what is saved, from one performance to the next. One that
/// writes nothing goes on, too, and leaves it as it is.
#[test]
fn a_performance_goes_on_after_the_one_before() {
    again_if_late(goes_on_after_the_one_before);
}

fn goes_on_after_the_one_before() {
    let text = "(Stored z :type Int :else 0)\n\
                (defisland a :tick 60 :resume true :out [(o (List Int) :init [])]\n\
                \u{20} (let [n (+ (prev n 0) 1) s (stored z)] (when (< n 25) (Save z (+ s 2))) (send [n s] -> o)))\n\
                (port a o)";
    let folder = Folder::new("one-after-the-other");
    let mut all = Vec::new();
    for k in 0..4 {
        let told = match k {
            3 => performed(&folder.project(text), 12, [false; 2], |_, _| {}),
            _ => folder.performed(text, 12),
        };
        let islands: &[&str] = if k == 0 { &[] } else { &["a"] };
        assert_eq!(goes_on(&told), (islands.to_vec(), vec![]), "{told:?}");
        all.extend(values(&told));
        if k == 2 {
            let before = folder.files();
            performed(&folder.project(text), 5, [false; 2], |_, _| {});
            assert!(!before.is_empty() && folder.files() == before);
        }
    }
    assert_eq!(all, values_of(&[text; 4], 12));

    // A program without such an island clears the folder, and what is broken is told.
    let break_all = |folder: &Folder| {
        for (path, bytes) in folder.files() {
            fs::write(path, &bytes[..bytes.len() / 2]).unwrap();
        }
    };
    let counts = &counts("n", 1, "");
    folder.performed(counts, 3);
    break_all(&folder);
    let told = folder.performed(counts, 3);
    assert_eq!(values(&told), values_of(&[counts], 3));
    let (on, anew) = goes_on(&told);
    assert!(on.is_empty() && anew.len() == 1, "{told:?}");
    folder.performed(&counts.replace(" :resume true", ""), 3);
    assert_eq!(folder.files(), []);
    // One that lies nowhere says so.
    let told = performed(&project(counts), 3, [true, false], |_, _| {});
    let gone = |of: &&Told| matches!(of, Told::Device { name, state: State::Gone(_) } if name.contains("snapshots"));
    assert_eq!(told.iter().filter(gone).count(), 1, "{told:?}");
}

/// STORE-23, ISLAND-04: islands that compute beside each other go on after a restart as those that compute one after the
/// other: each tick here takes long enough for a thread of its own, and reads what the others have sent.
#[test]
fn islands_beside_each_other_go_on() {
    again_if_late(go_on_beside_each_other);
}

fn go_on_beside_each_other() {
    let mut text = "(Stored z :type Int :else 0)\n".to_string();
    for (name, other, saves) in [
        ("a", "b", ""),
        ("b", "c", "(Save z (+ n (stored z)))"),
        ("c", "a", ""),
    ] {
        text += &format!(
            "(defisland {name} :tick 60 :resume true :out [(o Int :init 0)]\n\
             \u{20} (let [n (fold (+ (prev n 0) (port {other} o) (int (* 100.0 (random)))) (range 9000)\n\
             \u{20}            (fn [a k] (mod (+ (* a 7) k) 1009)))]\n\
             \u{20}   (send n -> o) {saves}))\n"
        );
    }
    text += "[(port a o) (port b o) (port c o) (stored z)]";
    let folder = Folder::new("beside-each-other");
    let mut all = Vec::new();
    for k in 0..4 {
        let told = folder.performed(&text, 30);
        let islands: &[&str] = if k == 0 { &[] } else { &["a", "b", "c"] };
        assert_eq!(goes_on(&told), (islands.to_vec(), vec![]), "{told:?}");
        all.extend(values(&told));
    }
    assert_eq!(all, values_of(&[&*text; 4], 30));
}

/// RASTER-16: a start with another size can do nothing with what is left, and takes nothing away from the next one that
/// can.
#[test]
fn a_start_in_another_size_destroys_nothing() {
    again_if_late(starts_in_another_size);
}

fn starts_in_another_size() {
    let (folder, text) = (Folder::new("another-size"), &*counts("n", 1, ""));
    let performs = |size| {
        let project = folder.project(text);
        let told = performed_in(size, &project, 5, [true, false], |_, _| {});
        let (on, anew) = goes_on(&told);
        assert_eq!(on.len() + anew.len(), 1, "{told:?}");
        (values(&told), on.len())
    };
    folder.performed(text, 5);
    let expected = values_of(&[text; 3], 5);
    let of = |run: usize| expected[5 * run..5 * (run + 1)].to_vec();
    let other = Size::Of(7, 7);
    assert_eq!(performs(other), (of(0), 0));
    assert_eq!(performs(SIZE), (of(1), 1));
    assert_eq!(performs(other), (of(1), 1));
    assert_eq!(performs(other), (of(2), 1));
    assert_eq!(performs(SIZE), (of(2), 1));
}

/// STORE-29, STORE-30: where a changed program has no place for what goes on, the version before performs, and is what a
/// recording holds, until someone lets that go.
#[test]
fn the_version_before_performs_until_a_loss_is_confirmed() {
    again_if_late(performs_until_a_loss_is_confirmed);
}

fn performs_until_a_loss_is_confirmed() {
    let folder = Folder::new("loss");
    let (first, second) = (&counts("n", 1, "") as &str, &counts("m", 1, "") as &str);
    folder.performed(first, 12);
    let to = folder.0.join("record.fuga");
    let mut record = Record::of(&folder.project(second), &to).unwrap();
    let mut told = Vec::new();
    performed(
        &folder.project(second),
        60,
        [true, false],
        |so_far, change| {
            let last = so_far.last().unwrap();
            assert_eq!(record.hear(last), Ok(None));
            if matches!(last, Told::Tick { number: 12, .. }) {
                change.send(Changed::Confirm(Instant::now())).unwrap();
            }
            told.push(last.clone());
        },
    );
    let changes: Vec<&Told> = told
        .iter()
        .filter(|of| matches!(of, Told::Swapped { .. } | Told::Kept { .. }))
        .collect();
    let [
        Told::Swapped {
            from: 1, project, ..
        },
        Told::Kept { reason, .. },
        Told::Swapped {
            from,
            project: next,
            confirm: true,
            ..
        },
    ] = &changes[..]
    else {
        panic!("{changes:?}");
    };
    assert_eq!((project.text(), next.text()), (first, second));
    assert_eq!(
        (reason.says.as_str(), project.program().name.as_str()),
        (LOSS, "a.fuga")
    );
    let values = values(&told);
    assert_eq!(values[..12], values_of(&[first; 2], 12)[12..]);
    let recorded = fs::read_to_string(&to).unwrap();
    let swap = format!("\n;; === swap {} confirm\n", from - 1);
    let (before, behind) = recorded.split_once(&swap).unwrap();
    assert!(
        before.starts_with(first) && behind.trim_end() == second,
        "{recorded}"
    );
    // What goes on from now on is the new one.
    let told = folder.performed(second, 3);
    assert_eq!(goes_on(&told), (vec!["a"], vec![]));
    // With the word given at once nothing waits.
    folder.performed(first, 3);
    let told = performed(&folder.project(first), 3, [true; 2], |_, _| {});
    assert!(
        !told.iter().any(|of| matches!(of, Told::Kept { .. })),
        "{told:?}"
    );
}

/// SWAP-35, SWAP-44, SWAP-45, STORE-29: a cell that has another name now goes on where a hint says so, and which of the
/// hints is of no use is told beside what else is found.
#[test]
fn a_hint_leads_from_the_run_before() {
    let hints = "(Moved [a n] [a m])\n(Moved [a o] [a m])\n";
    let first = &counts("n", 1, "");
    let second = &format!("{hints}{}", counts("m", 1, ""));
    let folder = Folder::new("hints");
    folder.performed(first, 12);
    let mut before = first;
    for _ in 0..2 {
        let told = folder.performed(second, 12);
        assert_eq!(goes_on(&told), (vec!["a"], vec![]), "{told:?}");
        let (ticks, found) = rehearsed_with_findings(&[before, second], 12, "");
        let expected: Vec<String> = ticks[12..]
            .iter()
            .map(|tick| in_short(tick.value.as_ref().unwrap()))
            .collect();
        if before == first {
            assert_eq!(values(&told), expected);
        }
        let lines = before.lines().count() as u32 + 1;
        let own: Vec<(String, u32)> = found
            .into_iter()
            .filter(|of| of.line > lines)
            .map(|of| (of.code, of.line - lines))
            .collect();
        assert!(!own.is_empty());
        let [Told::Findings(first), behind @ ..] = &told[..] else {
            panic!("{told:?}");
        };
        assert_eq!(in_lines(first), own);
        let again = |of: &Told| matches!(of, Told::Findings(_));
        assert!(!behind.iter().any(again), "{told:?}");
        before = second;
    }
}

/// The code of each and its line.
fn in_lines(findings: &[Placed]) -> Vec<(String, u32)> {
    let findings = findings.iter();
    findings.map(|of| (of.code.clone(), of.line)).collect()
}

/// SWAP-44, SWAP-52, STORE-30: a program that is not taken over a restart says of its hints what it says where it is saved
/// while the version before plays.
#[test]
fn a_hint_of_no_use_is_told_where_the_version_before_goes_on() {
    let first = &counts("n", 1, "");
    let second = &format!("(Moved [a o] [a m])\n{}", counts("m", 1, ""));
    let folder = Folder::new("no-use");
    folder.performed(first, 12);
    let told = folder.performed(second, 3);
    let [Told::Findings(at_first), ..] = &told[..] else {
        panic!("{told:?}");
    };
    let kept = |told: &[Told]| {
        let mut kept = told.iter().filter_map(|of| match of {
            Told::Kept { reason, findings } => Some((reason.says.clone(), in_lines(findings))),
            _ => None,
        });
        let one = kept.next();
        assert!(kept.next().is_none(), "{told:?}");
        one.unwrap()
    };
    let refused = kept(&told);
    assert_eq!(refused.1, in_lines(at_first));

    let saved = |so_far: &[Told], change: &Sender<Changed>| {
        if matches!(so_far.last(), Some(Told::Tick { number: 3, .. })) {
            let project = Ok(folder.project(second));
            let confirm = false;
            change.send(Changed::Version { project, confirm }).unwrap();
        }
    };
    let told = performed(&folder.project(first), 30, [false; 2], saved);
    assert_eq!(kept(&told), refused);
    assert!(!refused.1.is_empty());
}

/// SWAP-67, STORE-23: when each element of a `for-each` has computed something last lies in what is left, too. So the
/// program goes on alike, whether an operator that only one of them still calls is written out meanwhile or not.
#[test]
fn what_was_computed_last_goes_over_a_restart() {
    let island = |alone: usize, body: &str| {
        format!(
            "(defisland a :tick 60 :resume true :out [(o Int :init 0)]\n\
             \u{20} (let [t (+ (prev t 0) 1) a (* t t)\n\
             \u{20}       xs (for-each [x [1 2 3]] (if (or (= x {alone}) (< t 2)) {body} 0))]\n\
             \u{20}   (send (fold 0 xs (fn [y z] (+ y z))) -> o)))\n\
             (port a o)"
        )
    };
    let hint = "(Moved [a xs for-each (then) g d] [a xs for-each (then) d])";
    for alone in 1..=3 {
        let operator = "(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))";
        let first = format!("{operator}\n{}", island(alone, "(g a)"));
        let second = format!("{hint}\n{}", island(alone, "(let [d (- a (prev a 0))] d)"));
        let goes_on_as = |text: &str| {
            let (before, _) = runs(&first, SIZE, 5, Runs::default());
            let (run, _) = runs(text, SIZE, 6, before);
            assert_eq!((run.forgets, run.stays), (vec![], None));
            run.ticks
        };
        let expected = goes_on_as(&first);
        assert!(expected[1..].iter().any(|of| *of != expected[1]));
        assert_eq!(goes_on_as(&second), expected, "{second}");
    }
}

/// STORE-24: a program that is ended at any time goes on where it was a moment before.
#[test]
fn an_island_goes_on_after_the_end_of_the_power() {
    let folder = Folder::new("killed");
    let show = folder.0.join("a.fuga");
    fs::write(
        &show,
        counts("n", 1, "").replace("[(port a o) (let [m (+ (prev m 0) 1)] m)]", "(port a o)"),
    )
    .unwrap();
    let mut last = 0;
    for _ in 0..3 {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
        command
            .arg("play")
            .arg(&show)
            .args(["--json", "--size", "4x2"]);
        let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.stderr(Stdio::null()).spawn().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let values = lines.map_while(Result::ok).filter_map(|line| {
            let (_, value) = line.split_once("\"value\": \"")?;
            value.split_once('"')?.0.parse::<i32>().ok()
        });
        let shown: Vec<i32> = values.skip(1).take(40).collect();
        child.kill().unwrap();
        child.wait().unwrap();
        // It may have gone on for a while until it ended, and what it has left last may be from a while before.
        let begins = shown[0];
        assert!(
            begins > last - 30 && (last == 0 || begins > 30),
            "{begins} {last}"
        );
        last = *shown.last().unwrap();
    }
}
