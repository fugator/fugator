//! A program that plays while the ticks of its islands take long: they go on beside the others, and which tick sees what they
//! send hangs on how fast the computer is. The recording says for how long they have computed, and with it a rehearsal gives
//! the same. What that is, is not stated here (AGENTS.md rule 30).

use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fugator::command::Told;
use fugator::cost::Costs;
use fugator::files::Record;
use fugator::glance::{Glance, Looked};
use fugator::kernel::Blocks;
use fugator::play::{
    Change, Host, Incoming, New, Seen, Sent, begins_at, play, play_in_blocks, script_line,
    swap_line,
};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Tick, run};

/// The next of some numbers that look random, below this one.
fn next(seed: &mut u64, below: usize) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (*seed >> 33) as usize % below
}

/// Someone who plays, and whose computer is sometimes slow.
struct Evening {
    seed: u64,
    /// So many ticks of `show`.
    until: u64,
    /// The versions to come, each with the tick of `show` behind which it does, and whether someone has said yes to it.
    versions: Vec<(u64, String, bool)>,
    coming: Option<(String, bool)>,
    k: u64,
    /// How late it is, and in how many of a hundred ticks the computer hangs.
    late: Duration,
    hangs: usize,
    /// Whether it does so whenever another version is to come, and has done so for this one.
    hangs_at_a_swap: bool,
    has_hung: bool,
    /// Whether the engine stops at last at a tick of `main`.
    stops: bool,
    /// The recording: the lines of the ticks of `show` since the last version, and all before that.
    lines: Vec<(u64, String)>,
    record: String,
    ticks: Vec<Tick>,
    /// How many ticks have gone on beside others, and how often the computer has stood still.
    took: usize,
    stood: usize,
    swapped: usize,
    lost: usize,
    /// Where each `states` stands of which there was something to see, behind each tick.
    seen: Vec<Vec<usize>>,
    /// When each message left that has gone to a device.
    left: Vec<Duration>,
}

impl Evening {
    fn of(text: &str, seed: u64, until: u64) -> Evening {
        Evening {
            seed,
            until,
            versions: Vec::new(),
            coming: None,
            k: 0,
            late: Duration::ZERO,
            hangs: 0,
            hangs_at_a_swap: false,
            has_hung: false,
            stops: false,
            lines: Vec::new(),
            record: text.to_string(),
            ticks: Vec::new(),
            took: 0,
            stood: 0,
            swapped: 0,
            lost: 0,
            seen: Vec::new(),
            left: Vec::new(),
        }
    }

    /// Whoever hears all of this so late puts it in its place.
    fn writes(&mut self) {
        self.lines.sort_by_key(|of| of.0);
        for (k, line) in self.lines.drain(..) {
            self.record += "\n";
            self.record += &script_line(k, &line).unwrap();
        }
    }

    /// Plays this program, and the recording gives the same ticks.
    fn plays(mut self, text: &str) -> Evening {
        let blocks = Blocks {
            // Also where there is only one.
            threads: 3,
            apart: Duration::ZERO,
            ..Blocks::NONE
        };
        let played = play_in_blocks(&Program::new(text), blocks, &mut self);
        self.writes();
        let record = &self.record;
        assert!(
            match played {
                Outcome::Values { .. } => !self.stops,
                Outcome::Stop { .. } => self.stops,
                Outcome::Error { .. } => false,
            },
            "{played:?}\n{record}"
        );
        let recording = Recording::of_block(record, self.ticks.len());
        let again = run(&Program::new(record), &recording);
        let Outcome::Values { ticks, .. } = again else {
            panic!("{again:?}\n{record}");
        };
        for (k, (tick, was)) in ticks.iter().zip(&self.ticks).enumerate() {
            assert_eq!(
                format!("{tick:?}"),
                format!("{was:?}"),
                "tick {k}\n{record}"
            );
        }
        assert_eq!(ticks.len(), self.ticks.len());
        // What leaves first arrives first at a device (ISLAND-04).
        assert!(
            self.swapped > 0 || self.left.is_sorted(),
            "{:?}\n{record}",
            self.left
        );
        self
    }
}

impl Host for Evening {
    fn begins(&mut self, _: &[Finding]) {}

    fn goes_on_beside(&self) -> bool {
        true
    }

    fn is_late(&mut self, k: u64) -> Duration {
        // The time that the last ticks have caught up with.
        self.late = self.late.saturating_sub(begins_at(k) - begins_at(self.k));
        self.k = k;
        let comes = self.hangs_at_a_swap
            && self.coming.is_some()
            && !std::mem::replace(&mut self.has_hung, true);
        if comes || next(&mut self.seed, 100) < self.hangs {
            self.late += Duration::from_millis(20 + next(&mut self.seed, 300) as u64);
        }
        self.late
    }

    fn runs_like(&mut self, k: u64, line: &str) {
        self.stood += usize::from(line.contains(":stands"));
        // It goes on with the tick that is to begin then.
        self.lines.push((k, line.to_string()));
    }

    fn took(&mut self, k: u64, line: &str) {
        self.took += 1;
        self.lines.push((k, line.to_string()));
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.k = k;
        // So long does a tick of an island take, as far as the others can see.
        std::thread::sleep(Duration::from_micros(next(&mut self.seed, 4) as u64 * 30));
        let is_alone = self.versions.is_empty() && self.swapped == 0;
        let line = |at: usize| Incoming::Line(format!("regler {at}"));
        let come =
            (next(&mut self.seed, 8) == 0 && is_alone).then(|| line(next(&mut self.seed, 100)));
        (k < self.until).then(|| come.into_iter().collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
        self.lines.push((k, line.to_string()));
    }

    fn changes(&mut self) -> Option<New> {
        let k = self.k;
        let (_, text, confirm) = self.versions.pop_if(|of| of.0 <= k)?;
        self.coming = Some((text.clone(), confirm));
        self.has_hung = false;
        Some(New { text, confirm })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        let (text, confirm) = self.coming.take().expect("it has given one");
        match change {
            Change::Swapped { after } => {
                self.writes();
                self.record += &format!("\n{}\n{text}", swap_line(after, confirm));
                self.swapped += 1;
            }
            // The recording says nothing of it, for the version before it goes on.
            Change::Loses if !confirm => self.lost += 1,
            _ => panic!("{change:?}\n{}", self.record),
        }
    }

    fn sends(&mut self, sent: Vec<Sent>) {
        // How long its tick has taken shows in when a message leaves (ISLAND-07): not before the last tick of `show` whose
        // ticks beside it have all begun.
        let is_on_time = self.hangs == 0 && self.swapped == 0 && !self.hangs_at_a_swap;
        let begun = begins_at(self.k.saturating_sub(1));
        assert!(
            !is_on_time || sent.iter().all(|of| of.at >= begun),
            "{begun:?} {sent:?}"
        );
        self.left.extend(sent.iter().map(|of| of.at));
    }

    fn looks(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.seen.push(seen.states.iter().map(|of| of.at).collect());
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }
}

/// Bodies of an island with the outputs `n`, an `Int`, `x`, a `Float`, and `e`, events with an `Int`. They read what another
/// one, `OTHER`, sends.
const BODIES: &[&str] = &[
    "(let [c (+ (prev c 0) 1)] (send c -> n) (when (= (mod c 3) 0) (send c -> e)))",
    "(let [s (+ (* 0.9 (prev s 0.0)) (port OTHER x))] (send (+ (sin s) (* 10.0 (seconds tick-dt))) -> x))",
    "(for-each [w (port OTHER e)] (send (+ w 1) -> e)) (send (count (port OTHER e)) -> n)",
    "(send (random) -> x) (send (+ (control regler) (int (* 100.0 (random)))) -> n)",
    "(send (mod (+ (* 3 (port OTHER n)) 1) 1000) -> n) (when (> (random) 0.5) (send (port OTHER n) -> e))",
    "(let [xs (for-each [k (range 40)] (let [n (mod (+ (prev n k) (port OTHER n) 1) 1000)] n))] \
       (send (mod (fold 0 xs (fn [a k] (+ a k))) 1000) -> n) \
       (send (fold 0.0 xs (fn [a k] (+ (* a 0.5) (sin (float k))))) -> x))",
    "(Save z (+ (stored z) (port OTHER n) 1)) (send (stored z) -> n) (send (seconds now) -> x)",
    "(let [t (+ (prev t 0.0) (seconds tick-dt))] (send t -> x) (send (control regler) -> n))",
];

/// Three to five islands with clocks of their own, each reading one of the others or itself.
fn program(seed: &mut u64) -> String {
    let clocks = *seed;
    on_clocks(seed, clocks)
}

/// The same with the clocks of another one.
fn on_clocks(seed: &mut u64, mut clocks: u64) -> String {
    let count = 3 + next(seed, 3);
    let mut text = "(Control regler :default 3)\n(Stored z :type Int :else 0)\n\
                    (OscOut q :address \"127.0.0.1\" :port 9000)\n"
        .to_string();
    let mut saves = false;
    for k in 0..count {
        let clock = [
            "60",
            "50",
            "120",
            "7",
            "30",
            "240",
            "(block 8 :of 480)",
            ":display",
            "50 :on-overrun :skip",
            "20 :max-catchup 0.0",
        ][next(&mut clocks, 10)];
        let mut body = BODIES[next(seed, BODIES.len() - 1)];
        // Only one of them may write it.
        if body.contains("Save") && std::mem::replace(&mut saves, true) {
            body = BODIES[0];
        }
        let body = body.replace("OTHER", &format!("i{}", next(seed, count)));
        // Only what goes to a device leaves when the tick has ended where nobody else has noticed how long that took.
        let tells = match next(seed, 2) {
            0 => format!("(send (osc \"/i{k}\" 1) -> o)"),
            _ => String::new(),
        };
        text += &format!(
            "(defisland i{k} :tick {clock} :out [(n Int :init 0) (x Float :init 0.5) (e (Events Int)) \
             (o (Events OscMessage) :to q)] {body} {tells})\n"
        );
    }
    let reads = (0..count)
        .map(|k| format!("(port i{k} n) (int (* 1000.0 (port i{k} x))) (count (port i{k} e))"));
    text + &format!("[(stored z) {}]", reads.collect::<Vec<_>>().join(" "))
}

/// LAG-29, LAG-34 with ZS-10: the recording of an evening gives that evening, whichever ticks others have gone on beside.
#[test]
fn a_recording_says_how_long_ticks_have_computed() {
    let (mut seed, mut took) = (1177, 0);
    for k in 0..60 {
        let text = program(&mut seed);
        took += Evening::of(&text, k, 60).plays(&text).took;
    }
    assert!(took > 1000, "{took}");
}

/// LAG-02, LAG-27: also where the computer hangs again and again. What goes on beside the others does not stand still.
#[test]
fn also_where_the_computer_stands_still() {
    let (mut seed, mut took, mut stood) = (34, 0, 0);
    for k in 0..60 {
        let text = program(&mut seed);
        let evening = Evening {
            hangs: 5,
            ..Evening::of(&text, k, 120)
        };
        let evening = evening.plays(&text);
        (took, stood) = (took + evening.took, stood + evening.stood);
    }
    assert!(took > 1000 && stood > 100, "{took} {stood}");
}

/// ZS-10: also where the engine stops while others still compute, up to the tick at which it does.
#[test]
fn also_where_the_engine_stops() {
    let (mut seed, mut took) = (1269, 0);
    for k in 0..60 {
        let text = program(&mut seed);
        // It holds more than the engine counts.
        let stops = "(let [t (+ (prev t 0) 1)] (count (range (if (> t 40) 1000000000 t))))]";
        let text = format!("{} {stops}", text.strip_suffix(']').unwrap());
        let evening = Evening {
            stops: true,
            ..Evening::of(&text, k, 200)
        };
        let evening = evening.plays(&text);
        assert_eq!(evening.ticks.len(), 40);
        took += evening.took;
    }
    assert!(took > 1000, "{took}");
}

/// LAG-12, SWAP-01: a tick that has begun belongs to its version, and the swap waits for it.
#[test]
fn also_over_a_swap() {
    let (mut seed, mut took, mut swapped) = (12, 0, 0);
    for k in 0..60 {
        let old = program(&mut seed);
        let new = old.replacen("* 1000.0", "* 10.0", 2);
        let evening = Evening {
            versions: vec![(70, old.clone(), true), (20, new, true)],
            hangs: k as usize % 2 * 5,
            ..Evening::of(&old, k, 120)
        };
        let evening = evening.plays(&old);
        (took, swapped) = (took + evening.took, swapped + evening.swapped);
    }
    assert!(took > 1000 && swapped > 60, "{took} {swapped}");
}

/// LAG-02, LAG-08, LAG-12: where the computer hangs when another version comes, an island of which that has no tick to compute
/// behind it computes the last one before it.
#[test]
fn also_over_a_swap_while_the_computer_hangs() {
    let (mut seed, mut swapped, mut lost) = (177, 0, 0);
    for k in 0..60 {
        let (mut same, clocks) = (seed, seed ^ 0xabcd_ef00_1234);
        let old = program(&mut seed);
        let mut versions = vec![(1100, old.clone(), true)];
        // Without its islands it holds nothing any more that was in them (SWAP-01).
        let nothing = "(Control regler :default 3)";
        versions.extend((2..10).rev().map(|n| (n * 100, nothing.to_string(), false)));
        versions.push((20, on_clocks(&mut same, clocks), true));
        let evening = Evening {
            versions,
            hangs_at_a_swap: true,
            ..Evening::of(&old, k, 1500)
        };
        let evening = evening.plays(&old);
        (swapped, lost) = (swapped + evening.swapped, lost + evening.lost);
    }
    assert!(swapped > 60 && lost > 60, "{swapped} {lost}");
}

/// Three islands that count, on clocks of which some leave out what was due and others tick seldom.
fn counters(seed: &mut u64) -> String {
    let quick = [
        "240 :on-overrun :skip",
        "240 :max-catchup 0.0",
        "120 :max-catchup 0.0",
        "60 :on-overrun :skip",
        "(block 4 :of 960)",
        ":display",
        "240",
    ];
    let slow = ["1", "2", "3 :on-overrun :skip", "7", "(block 128 :of 480)"];
    let mut island = |k: usize| {
        let clock = match next(seed, 2) {
            0 => quick[next(seed, quick.len())],
            _ => slow[next(seed, slow.len())],
        };
        let other = next(seed, 3);
        format!(
            "(defisland i{k} :tick {clock} :out [(n Int :init 0) (m Int :init 0)] \
             (send (let [c (+ (prev c 0) 1)] c) -> n) (send (port i{other} n) -> m))\n"
        )
    };
    let islands: String = (0..3).map(&mut island).collect();
    islands + "[(port i0 n) (port i1 n) (port i2 n) (port i0 m) (port i1 m) (port i2 m)]"
}

/// LAG-08, LAG-12: which of its ticks an island computes before a swap in a gap, the recording says as well, however its
/// clock changes there.
#[test]
fn also_over_many_swaps_in_a_gap() {
    let (mut seed, mut swapped, mut lost) = (77, 0, 0);
    for k in 0..200 {
        let old = counters(&mut seed);
        let mut version = |n: u64| {
            let after = n * 45 + next(&mut seed, 30) as u64;
            // Without its islands it would lose what they have counted.
            match next(&mut seed, 3) {
                0 => (after, "[0]".to_string(), false),
                _ => (after, counters(&mut seed), true),
            }
        };
        let versions = (1..12).rev().map(&mut version).collect();
        let evening = Evening {
            versions,
            hangs: k as usize % 2 * 4,
            hangs_at_a_swap: true,
            ..Evening::of(&old, k, 640)
        };
        let evening = evening.plays(&old);
        (swapped, lost) = (swapped + evening.swapped, lost + evening.lost);
    }
    assert!(swapped > 300 && lost > 100, "{swapped} {lost}");
}

/// What is in an island is to be seen as well while its tick goes on beside the others.
#[test]
fn an_island_is_seen_while_it_computes() {
    let island = |name: &str| {
        format!(
            "(defisland {name} :tick 120 :out [(n Int :init 0)]\n  (let [s (states (Hier) ((Hier) (to (Dort) :after 0.05)) \
             ((Dort) (to (Hier) :after 0.03)))]\n    (send (match s ((Hier) 1) ((Dort) 2)) -> n)))\n"
        )
    };
    let text = format!(
        "(defenum Ort (Hier) (Dort))\n(Control regler :default 0)\n{}(+ (port a n) (port b n) (port c n))",
        ["a", "b", "c"].map(island).concat()
    );
    let evening = Evening::of(&text, 3, 600).plays(&text);
    assert!(evening.took > 100, "{}", evening.took);
    let places: Vec<usize> = text.match_indices("(states").map(|of| of.0).collect();
    assert!(
        evening.seen.iter().all(|of| *of == places),
        "{:?}",
        evening.seen
    );
    assert_eq!(evening.seen.len(), evening.ticks.len());
}

/// Someone who wants to see what the expressions give and cost, and what that was behind each tick.
#[derive(Default)]
struct Looks {
    ticks: usize,
    took: usize,
    values: Vec<Arc<[Looked]>>,
    costs: Vec<Costs>,
}

impl Host for Looks {
    fn begins(&mut self, _: &[Finding]) {}

    fn goes_on_beside(&self) -> bool {
        true
    }

    fn comes_in(&mut self, _: u64) -> Option<Vec<Incoming>> {
        // A tick of the island takes far longer than that, and how long nobody knows.
        std::thread::sleep(Duration::from_micros(200));
        (self.took < 40 && self.ticks < 100_000).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn took(&mut self, _: u64, _: &str) {
        self.took += 1;
    }

    fn looks(&self) -> bool {
        true
    }

    fn watches(&self) -> bool {
        true
    }

    fn measures(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.values.push(seen.values);
        if let Some(costs) = seen.costs.filter(|_| self.ticks.is_multiple_of(30)) {
            self.costs.push(Costs::of(&costs));
        }
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        self.ticks += 1;
        ControlFlow::Continue(())
    }
}

/// Whoever looks while an island is busy with a tick sees what the one before gave, and what its ticks cost, also where it
/// is always busy when someone looks.
#[test]
fn what_an_island_gives_is_seen_while_it_computes() {
    let text = "(defisland slow :tick 60 :out [(n Int :init 0)]\n  \
                (let [c (+ (prev c 0) 1) s (fold 0.0 (range 20000) (fn [a k] (+ (* a (random)) (sin (float k)))))]\n    \
                (send (if (> s 1000.0) 0 c) -> n)))\n(port slow n)";
    let blocks = Blocks {
        threads: 2,
        apart: Duration::ZERO,
        ..Blocks::NONE
    };
    let mut looks = Looks::default();
    let played = play_in_blocks(&Program::new(text), blocks, &mut looks);
    assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
    assert!(looks.took >= 40, "{}", looks.took);
    let counts = text.find("(+ (prev c 0) 1)").unwrap();
    let count = |values: &Arc<[Looked]>| {
        let of = values.iter().find(|of| of.at.start == counts);
        of.map(|of| of.gives.as_ref().and_then(Glance::number).unwrap())
    };
    let counted: Vec<Option<f64>> = looks.values.iter().map(count).collect();
    let first = counted.iter().position(Option::is_some).unwrap();
    // Once it has been seen it is always there, and it is not always the same.
    assert!(counted[first..].iter().all(Option::is_some), "{counted:?}");
    let mut each: Vec<f64> = counted.into_iter().flatten().collect();
    assert!(each.is_sorted(), "{each:?}");
    each.dedup();
    assert!(each.len() > 3, "{each:?}");
    let of_it = |of: &Costs| of.islands.iter().any(|of| of.name == "slow");
    let first = looks.costs.iter().position(of_it).unwrap();
    assert!(looks.costs[first..].iter().all(of_it));
}

/// Someone who plays in real time until this holds, or for a minute: how much a slow computer does in a second nobody knows.
struct Now {
    until: fn(&Now) -> bool,
    holds: bool,
    begun: Instant,
    ticks: usize,
    /// How many ticks there were at the begin of each tick of `show`.
    at: Vec<(u64, usize)>,
    /// How many came while a tick of an island was computing.
    beside: Vec<usize>,
}

impl Host for Now {
    fn begins(&mut self, _: &[Finding]) {
        self.begun = Instant::now();
    }

    fn goes_on_beside(&self) -> bool {
        true
    }

    fn is_late(&mut self, k: u64) -> Duration {
        self.begun.elapsed().saturating_sub(begins_at(k))
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        std::thread::sleep(begins_at(k).saturating_sub(self.begun.elapsed()));
        self.at.push((k, self.ticks));
        self.holds = (self.until)(self);
        let goes_on = !self.holds && self.begun.elapsed() < Duration::from_secs(60);
        goes_on.then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn took(&mut self, k: u64, line: &str) {
        assert!(line.starts_with("slow :takes "), "{line}");
        let begun = self.at.iter().rfind(|of| of.0 <= k).unwrap();
        self.beside.push(self.ticks - begun.1);
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        self.ticks += 1;
        ControlFlow::Continue(())
    }
}

/// LAG-29: an island whose ticks take long holds up nobody else.
#[test]
fn a_slow_island_holds_up_nobody() {
    let text = "(defisland slow :tick 30 :out [(x Float :init 0.0)]\n  \
                (send (fold 0.0 (range 200000) (fn [a k] (+ (* a (random)) (sin (float k))))) -> x))\n(port slow x)";
    let mut now = Now {
        until: |now| now.beside.iter().any(|&ticks| ticks > 1),
        holds: false,
        begun: Instant::now(),
        ticks: 0,
        at: Vec::new(),
        beside: Vec::new(),
    };
    let played = play(&Program::new(text), None, &mut now);
    assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
    assert!(now.holds, "{:?}", now.beside);
}

/// A folder of its own, which goes with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = format!("fugator-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// LAG-34: how long a tick has computed is told late, and stands in the file before the lines of later ticks.
#[test]
fn a_recording_holds_its_lines_in_the_order_of_their_ticks() {
    let folder = Folder::new("lines");
    let to = folder.0.join("evening.fuga");
    let mut record = Record::of(&project("0\n"), &to).unwrap();
    let (mut seed, mut late) = (7, 0);
    let (mut text, mut lines, mut begun) = ("0\n".to_string(), Vec::new(), 0);
    let whole = |text: &str, lines: &[(u64, String)]| {
        let mut lines = lines.to_vec();
        lines.sort_by_key(|of| of.0);
        let lines = lines
            .iter()
            .map(|(at, line)| script_line(*at, line).unwrap() + "\n");
        text.to_string() + &lines.collect::<String>()
    };
    for k in 0..3000 {
        let (after, line) = (0, format!("i {k}"));
        let told = match next(&mut seed, 100) {
            0 => {
                text = whole(&text, &lines) + &format!("{}\n{k}\n", swap_line(k, false));
                (lines, begun) = (Vec::new(), k);
                Told::Swapped {
                    from: k as usize + 1,
                    findings: Vec::new(),
                    project: project(&format!("{k}\n")),
                    confirm: false,
                }
            }
            1..50 => {
                lines.push((k, line.clone()));
                Told::Heard { at: k, after, line }
            }
            _ => {
                let at = k - next(&mut seed, 30).min((k - begun) as usize) as u64;
                late += usize::from(lines.iter().any(|of| of.0 > at));
                lines.push((at, line.clone()));
                Told::Lasted { at, after, line }
            }
        };
        assert_eq!(record.hear(&told), Ok(None));
        if k % 50 == 0 {
            assert_eq!(std::fs::read_to_string(&to).unwrap(), whole(&text, &lines));
        }
    }
    assert_eq!(std::fs::read_to_string(&to).unwrap(), whole(&text, &lines));
    assert!(late > 500, "{late}");
}

/// Where such a line comes so late that its place is not known any more, the recording ends, and says until where it holds.
#[test]
fn a_recording_ends_where_a_tick_has_computed_for_too_long() {
    let folder = Folder::new("long");
    let to = folder.0.join("evening.fuga");
    let mut record = Record::of(&project("0\n"), &to).unwrap();
    for at in [0, 1, 100_000] {
        let (after, line) = (at as usize, "i 1".to_string());
        assert_eq!(record.hear(&Told::Heard { at, after, line }), Ok(None));
    }
    let before = std::fs::read_to_string(&to).unwrap();
    let line = "i 2".to_string();
    let told = Told::Lasted {
        at: 0,
        after: 7,
        line,
    };
    let lost = record.hear(&told);
    assert!(
        matches!(lost, Ok(Some(Told::Lost { after: 7, .. }))),
        "{lost:?}"
    );
    assert!(record.is_over());
    assert_eq!(std::fs::read_to_string(&to).unwrap(), before);
}
