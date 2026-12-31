//! A program that plays while the ticks of its islands take long: they go on beside the others, and which tick sees what they
//! send hangs on how fast the computer is. The recording says for how long they have computed, and with it a rehearsal gives
//! the same. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;

use std::collections::BTreeSet;
use std::ops::{ControlFlow, Range};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use device::StepByStep;

use fugator::command::Told;
use fugator::cost::Costs;
use fugator::files::Record;
use fugator::glance::{Glance, Looked};
use fugator::kernel::{Blocks, Device, Given, Kernel, Outside, Refusal};
use fugator::play::{
    Change, Host, Incoming, New, Peripheral, Seen, Sent, begins_at, play, play_in_blocks,
    script_line, swap_line,
};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Tick, Value, run};

/// The next of some numbers that look random, below this one.
fn next(seed: &mut u64, below: usize) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (*seed >> 33) as usize % below
}

/// How many ticks go on beside others depends on the computer and on what else it does: on Windows it can be one of twenty.
/// So a test that wants many plays more evenings, or a longer one, until there are enough, up to so many times as many.
const MORE: u64 = 20;

/// Someone who plays, and whose computer is sometimes slow.
struct Evening {
    seed: u64,
    /// So many ticks of `show`, and more until so many ticks have gone on beside others ([`MORE`]).
    until: u64,
    until_took: usize,
    /// So many ticks of `main` it wants, whether it says so before, and for how long it waits at the end for what is due before
    /// that.
    wants: usize,
    says_so: bool,
    lasts: Duration,
    /// The versions to come, each with the tick of `show` behind which it does, and whether someone has said yes to it.
    versions: Vec<(u64, String, bool)>,
    coming: Option<(String, bool)>,
    /// Whether it goes on until each of them has come or not: how many ticks that takes hangs on the computer.
    until_they_came: bool,
    /// The time of day is to come in, for the version to come needs it.
    tells_time: bool,
    k: u64,
    /// How late it is, and in how many of a hundred ticks the computer hangs.
    late: Duration,
    hangs: usize,
    /// Whether it does so whenever another version is to come, and has done so for this one.
    hangs_at_a_swap: bool,
    has_hung: bool,
    /// For how long each tick of `show` stands still while a version is to come: so what computes beside it can end in the
    /// middle of one.
    lingers: Duration,
    /// Whether the engine stops at last at a tick of `main`.
    stops: bool,
    /// Or at one of an island, which may have gone on beside some of `main`.
    stops_beside: bool,
    /// Or at the first one of each version to come, so that the one before goes on, and how often it has.
    stops_later: bool,
    kept: usize,
    /// Whether there is now and then time until the next tick of `show`.
    waits: bool,
    /// A device that computes the rasters, and in how many ticks of `show` it was computing one.
    draws: Option<Slow>,
    drew: usize,
    /// The recording: the lines of the ticks of `show` since the last version, and all before that.
    lines: Vec<(u64, String)>,
    record: String,
    ticks: Vec<Tick>,
    /// How many of these have come since the last one of `show` was to begin, and how many of them can lie in one of those.
    at_once: usize,
    in_one: usize,
    /// How many ticks have gone on beside others, how many of these were ones of `main`, and how often the computer has stood
    /// still.
    took: usize,
    of_main: usize,
    stood: usize,
    swapped: usize,
    lost: usize,
    /// Where each `states` stands of which there was something to see, behind each tick.
    seen: Vec<Vec<usize>>,
    /// Whether someone wants to see what the expressions give, how often there was something new to see, and at which places.
    watches: bool,
    looked: usize,
    known: BTreeSet<usize>,
    /// When each message left that has gone to a device, and what it is, and how many had when the end came.
    left: Vec<(Duration, Value)>,
    left_before: usize,
    /// Someone presses Panic for this tick of `show` for sure.
    panics_at: Option<u64>,
    /// How often someone has, whether the pictures are black, and how often that has changed while the device computed one.
    panics: usize,
    is_put_out: bool,
    put_out: usize,
}

impl Evening {
    fn of(text: &str, seed: u64, until: u64) -> Evening {
        Evening {
            seed,
            until,
            until_took: 0,
            wants: usize::MAX,
            says_so: false,
            lasts: Duration::MAX,
            versions: Vec::new(),
            coming: None,
            until_they_came: false,
            tells_time: false,
            k: 0,
            late: Duration::ZERO,
            hangs: 0,
            hangs_at_a_swap: false,
            has_hung: false,
            lingers: Duration::ZERO,
            stops: false,
            stops_beside: false,
            stops_later: false,
            kept: 0,
            waits: false,
            draws: None,
            drew: 0,
            lines: Vec::new(),
            record: text.to_string(),
            ticks: Vec::new(),
            at_once: 0,
            in_one: 1,
            took: 0,
            of_main: 0,
            stood: 0,
            swapped: 0,
            lost: 0,
            seen: Vec::new(),
            watches: false,
            looked: 0,
            known: BTreeSet::new(),
            left: Vec::new(),
            left_before: 0,
            panics_at: None,
            panics: 0,
            is_put_out: false,
            put_out: 0,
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

    /// Plays this program.
    fn plays_once(&mut self, text: &str) {
        let blocks = Blocks {
            // Also where there is only one.
            threads: 3,
            apart: Duration::ZERO,
            ..Blocks::NONE
        };
        let played = match self.draws.clone() {
            Some(mut device) => play(&Program::new(text), Some(&mut device), self),
            None => play_in_blocks(&Program::new(text), blocks, self),
        };
        self.writes();
        let record = &self.record;
        assert!(
            match played {
                Outcome::Values { .. } => !self.stops,
                Outcome::Stop { .. } => self.stops || self.stops_beside,
                Outcome::Error { .. } => false,
            },
            "{played:?}\n{record}"
        );
        // Also where the program has stopped in the tick of `show` in which someone has pressed it.
        assert_eq!(self.is_put_out, self.panics % 2 == 1, "{record}");
    }

    /// Plays this program, and the recording gives the same ticks.
    fn plays(mut self, text: &str) -> Evening {
        self.plays_once(text);
        let record = &self.record;
        let rehearsed = |count| run(&Program::new(record), &Recording::of_block(record, count));
        let mut count = self.ticks.len();
        let mut again = rehearsed(count);
        // A rehearsal waits for the tick of the island, and has none of those of `main` behind it.
        while self.stops_beside && matches!(again, Outcome::Stop { .. }) {
            count -= 1;
            assert!(self.ticks.len() - count < 40, "{record}");
            again = rehearsed(count);
        }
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
        assert_eq!(ticks.len(), count);
        // What leaves first arrives first at a device (ISLAND-04).
        let left = &self.left;
        assert!(left.is_sorted_by_key(|of| of.0), "{left:?}\n{record}");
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
        (self.k, self.at_once) = (k, 0);
        // It holds from that tick of `show` on, whatever `main` computes (CUE-49), but where the run ends before that tick.
        let ends = self.wants().is_some_and(|wants| wants == self.ticks.len());
        assert!(
            ends || self.is_put_out == (self.panics % 2 == 1),
            "{:?}",
            self.lines
        );
        let comes = self.hangs_at_a_swap
            && self.coming.is_some()
            && !std::mem::replace(&mut self.has_hung, true);
        if comes || next(&mut self.seed, 100) < self.hangs {
            self.late += Duration::from_millis(20 + next(&mut self.seed, 300) as u64);
        }
        self.late
    }

    fn waits_at_the_end(&self) -> Duration {
        self.lasts
    }

    fn has_time(&mut self, _: u64) -> Option<Duration> {
        self.at_once = 0;
        let has_time = self.waits && next(&mut self.seed, 3) > 0;
        has_time.then(|| Duration::from_micros(next(&mut self.seed, 6) as u64 * 20))
    }

    fn runs_like(&mut self, k: u64, line: &str) {
        self.stood += usize::from(line.contains(":stands"));
        // It goes on with the tick that is to begin then.
        self.lines.push((k, line.to_string()));
    }

    fn took(&mut self, k: u64, line: &str) {
        self.took += 1;
        self.of_main += usize::from(line.starts_with("main "));
        self.lines.push((k, line.to_string()));
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        // Where the computer has stood still, it goes on with the tick that is to begin now.
        self.late = self.late.saturating_sub(begins_at(k) - begins_at(self.k));
        self.k = k;
        // So long does a tick of an island take, as far as the others can see.
        std::thread::sleep(Duration::from_micros(next(&mut self.seed, 4) as u64 * 30));
        if let Some(device) = &self.draws {
            self.drew += usize::from(device.computes.load(Ordering::Relaxed));
            std::thread::sleep(device.takes / 10);
            if let Some(beside) = &device.beside {
                let begun = if k < self.until { k } else { u64::MAX };
                beside.show.store(begun, Ordering::Relaxed);
            }
        }
        if self.coming.is_some() {
            std::thread::sleep(self.lingers);
        }
        let is_alone = self.versions.is_empty() && self.coming.is_none() && self.swapped == 0;
        let come = is_alone.then(|| match next(&mut self.seed, 40) {
            0..5 => Some(format!("regler {}", next(&mut self.seed, 100))),
            // For everyone who sees it, it holds from now on (CUE-49). A picture that has made way for a version is given before
            // its tick has ended, and cannot say yet what comes until then.
            5 if self.kept == 0 => Some("(Panic)".to_string()),
            _ => None,
        });
        let come = match self.panics_at == Some(k) {
            true => Some("(Panic)".to_string()),
            false => come.flatten(),
        };
        let time = std::mem::take(&mut self.tells_time)
            .then(|| Incoming::Clock("wall-clock 2026-12-24T18:29:59+01:00".to_string()));
        let come = time.into_iter().chain(come.map(Incoming::Line));
        let is_coming = self.coming.is_some() || !self.versions.is_empty();
        let lacks = self.took < self.until_took || self.until_they_came && is_coming;
        let goes_on = k < self.until || lacks && k < MORE * self.until;
        self.left_before = self.left.len();
        goes_on.then(|| come.collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
        self.panics += usize::from(line == "(Panic)");
        self.lines.push((k, line.to_string()));
    }

    fn puts_out(&mut self, is_dark: bool) {
        assert_ne!(is_dark, self.is_put_out, "{:?}", self.lines);
        self.is_put_out = is_dark;
        let computes = |of: &Slow| of.computes.load(Ordering::Relaxed);
        self.put_out += usize::from(self.draws.as_ref().is_some_and(computes));
    }

    fn loads(&mut self, _: &[Peripheral]) {
        let coming = self.coming.as_ref();
        self.tells_time = coming.is_some_and(|(text, _)| text.contains("wall-clock"));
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
            Change::Kept { .. } if self.stops_later => self.kept += 1,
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
        self.left
            .extend(sent.into_iter().map(|of| (of.at, of.message)));
    }

    fn looks(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.seen.push(seen.states.iter().map(|of| of.at).collect());
        // What has been seen once is not forgotten, whatever goes on beside the others.
        let known: BTreeSet<usize> = seen.values.iter().map(|of| of.at.start).collect();
        assert!(known.is_superset(&self.known), "{:?}", self.lines);
        self.looked += usize::from(!known.is_empty());
        self.known = known;
    }

    fn watches(&self) -> bool {
        self.watches
    }

    fn wants(&self) -> Option<usize> {
        self.says_so.then_some(self.wants)
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        if self.ticks.len() == self.wants {
            assert!(!self.says_so, "{:?}", self.lines);
            return ControlFlow::Break(());
        }
        // Whoever shows it has heard of Panic before that, unless that is off again since the tick has ended.
        let is_off = self.panics.is_multiple_of(2);
        assert!(
            !tick.is_dark || self.is_put_out || is_off,
            "{:?}",
            self.lines
        );
        self.ticks.push(tick);
        // However late it is, `main` computes only the last tick that is due (LAG-08): one of each version at a swap.
        self.at_once += 1;
        assert!(self.at_once <= 3 * self.in_one, "{:?}", self.lines);
        ControlFlow::Continue(())
    }
}

/// A device that takes so long for each raster.
#[derive(Clone, Default)]
struct Slow {
    takes: Duration,
    /// Or only for the first of so many, and for each other one less than half of that; 0 where it does so for each.
    seldom: usize,
    drawn: usize,
    computes: Arc<AtomicBool>,
    beside: Option<Beside>,
}

/// It takes until so many ticks of `show` have begun beside it, however quick the computer is.
#[derive(Clone, Default)]
struct Beside {
    ticks: u64,
    /// Or for so long, where the others can come to wait for it; without that for 20 seconds.
    at_most: Option<Duration>,
    show: Arc<AtomicU64>,
    /// For how many rasters it did, and for how many none has begun although it has waited for long.
    rasters: Arc<AtomicUsize>,
    alone: Arc<AtomicUsize>,
}

impl Beside {
    fn waits(&self) {
        self.rasters.fetch_add(1, Ordering::Relaxed);
        let show = || self.show.load(Ordering::Relaxed);
        let (from, ends) = (
            show(),
            Instant::now() + self.at_most.unwrap_or(Duration::from_secs(20)),
        );
        while show() < from.saturating_add(self.ticks) {
            if Instant::now() > ends {
                self.alone.fetch_add(1, Ordering::Relaxed);
                break;
            }
            std::thread::sleep(Duration::from_micros(100));
        }
    }
}

impl Device for Slow {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let takes = match self.drawn % self.seldom.max(1) {
            0 => self.takes,
            k => self.takes * (k as u32 * 7 % 5) / 10,
        };
        self.drawn += 1;
        self.computes.store(true, Ordering::Relaxed);
        std::thread::sleep(takes);
        if let Some(beside) = &self.beside {
            beside.waits();
        }
        self.computes.store(false, Ordering::Relaxed);
        StepByStep::default().texels(kernel, sides, outside)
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
    for k in 0..MORE * 60 {
        if k >= 60 && took > 1000 {
            break;
        }
        let text = program(&mut seed);
        took += Evening::of(&text, k, 60).plays(&text).took;
    }
    assert!(took > 1000, "{took}");
}

/// The same program where `main` sends numbers that islands read, saves one of its own, or sends to a device.
fn that_tells(text: &str, seed: &mut u64) -> String {
    let (islands, reads) = text.rsplit_once("\n[").unwrap();
    let mut islands = islands.to_string();
    let mut tells = String::new();
    if next(seed, 3) > 0 {
        tells += "\n(send n -> n)\n(send (sin (port i1 x)) -> x)\n\
                  (when (> (random) 0.5) (send (port i2 n) -> e))";
        for (of, main) in [
            ("n)", "(port main n :init 0)"),
            ("x)", "(port main x :init 0.5)"),
            ("e)", "(port main e :read :all)"),
        ] {
            let k = next(seed, 3);
            islands = islands.replace(&format!("(port i{k} {of}"), main);
        }
    }
    if next(seed, 3) == 0 {
        islands += "\n(Stored y :type Int :else 0)";
        tells += "\n(Save y (mod (+ (stored y) n 1) 1000))";
    }
    if next(seed, 3) == 0 {
        tells += "\n(send (osc \"/main\" n) -> q)";
    }
    format!("{islands}\n(let [n (port i0 n)]{tells}\n[{reads})")
}

/// LAG-10, LAG-34 with ZS-10: also where what `main` computes for so long is more than a picture.
#[test]
fn also_where_others_see_what_main_sends() {
    let (mut seed, mut took, mut swapped) = (1287, 0, 0);
    for k in 0..MORE * 90 {
        if k >= 90 && took > 500 {
            break;
        }
        // Of a few of them the engine does not know what `main` sends (box `signatures`).
        let text = loop {
            let text = program(&mut seed);
            let text = that_tells(&text, &mut seed);
            let first = run(&Program::new(&text), &Recording::ticks(1));
            if !matches!(first, Outcome::Stop { .. }) {
                break text;
            }
        };
        let mut versions = Vec::new();
        if k % 3 == 2 {
            versions.push((20, text.replacen("(sin (port ", "(cos (port ", 9), true));
        }
        let evening = Evening {
            hangs: k as usize % 2 * 5,
            waits: k % 4 < 2,
            versions,
            ..Evening::of(&text, k, 160)
        };
        let evening = evening.plays(&text);
        (took, swapped) = (took + evening.of_main, swapped + evening.swapped);
    }
    assert!(took > 500 && swapped > 10, "{took} {swapped}");
}

/// LAG-10, LAG-34 with ZS-10: also on a screen that shows more pictures than `show` has ticks, so that two of them lie in one.
#[test]
fn also_on_a_quicker_screen() {
    let (mut seed, mut took, mut swapped) = (144, 0, 0);
    for k in 0..MORE * 60 {
        if k >= 60 && took > 1000 {
            break;
        }
        let text = program(&mut seed);
        let rate = ["144", "240", "121"][k as usize % 3];
        let (islands, reads) = text.rsplit_once("\n[").unwrap();
        let text = format!(
            "{islands}\n(Venue F (Output wall :display 1 :rate {rate}))\n(let [n (port i0 n)]\n\
             (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x (float n) 0.0))))\n[n {reads})"
        );
        let mut versions = Vec::new();
        if k % 4 == 3 {
            versions.push((30, text.replacen("(sin (port ", "(cos (port ", 9), true));
        }
        let evening = Evening {
            hangs: k as usize % 2 * 5,
            waits: k % 4 < 2,
            versions,
            in_one: 2,
            ..Evening::of(&text, k, 160)
        };
        let evening = evening.plays(&text);
        (took, swapped) = (took + evening.of_main, swapped + evening.swapped);
    }
    assert!(took > 1000 && swapped > 5, "{took} {swapped}");
}

/// LAG-10, LAG-34 with ZS-10: also where a device computes the pictures. The others do not wait for it, and it is where the next
/// tick of `main` needs it. Nor does whoever hears of Panic (CUE-49).
#[test]
fn also_where_a_device_takes_long() {
    let (mut seed, mut took, mut drew, mut swapped, mut put_out) = (128, 0, 0, 0, 0);
    for k in 0..MORE * 12 {
        if k >= 12 && took > 20 && drew > 100 && put_out > 3 {
            break;
        }
        let text = program(&mut seed);
        let (islands, _) = text.rsplit_once("\n[").unwrap();
        let count = 1 + next(&mut seed, 3);
        let rasters = (0..count).map(|k| {
            format!(
                "(* (generate (pixels 5 3) (fn [p] (+ (* p.uv.x (float n)) (sin (float (+ t {k})))))) 0.5)"
            )
        });
        let text = format!(
            "{islands}\n(let [n (+ (prev n 0) (port i0 n)) t (+ (prev t 0) 1)]\n(+ (fill (pixels 5 3) 1.0) {}))",
            rasters.collect::<Vec<_>>().join(" ")
        );
        let versions = match k % 3 {
            2 => vec![(20, text.replacen("p.uv.x", "p.uv.y", 9), true)],
            _ => Vec::new(),
        };
        // A version waits until a whole picture has shown that it can come.
        let until = if versions.is_empty() { 150 } else { 400 };
        let evening = Evening {
            hangs: k as usize % 2 * 5,
            waits: k % 4 < 2,
            versions,
            draws: Some(Slow {
                takes: Duration::from_millis(12),
                ..Slow::default()
            }),
            ..Evening::of(&text, k, until)
        };
        let evening = evening.plays(&text);
        (took, swapped) = (took + evening.of_main, swapped + evening.swapped);
        drew += evening.drew;
        put_out += evening.put_out;
    }
    assert!(
        took > 20 && drew > 100 && swapped > 1 && put_out > 3,
        "{took} {drew} {swapped} {put_out}"
    );
}

/// LAG-10, LAG-34 with ZS-10: also where only a few of the pictures take long, so that the others wait again for those behind
/// them, and where one sends something and the next one does not.
#[test]
fn also_where_a_picture_takes_long_now_and_then() {
    let (mut seed, mut took, mut waited) = (694, 0, 0);
    for k in 0..MORE * 24 {
        if k >= 24 && took > 100 {
            break;
        }
        let text = program(&mut seed);
        let rate = ["144", "100", "240", "60"][k as usize % 4];
        let (islands, _) = text.rsplit_once("\n[").unwrap();
        let mut islands = islands.to_string();
        let mut tells = String::new();
        if k % 3 > 0 {
            let of = next(&mut seed, 3);
            islands = islands.replace(&format!("(port i{of} e)"), "(port main e :read :all)");
            tells += "(when (> (random) 0.6) (send n -> e)) ";
        }
        if k % 3 < 2 {
            tells += "(when (> (random) 0.8) (send (osc \"/main\" n) -> q)) ";
        }
        let text = format!(
            "{islands}\n(Venue F (Output wall :display 1 :rate {rate}))\n\
             (let [n (mod (+ (prev n 0) (port i0 n) 1) 1000)]\n{tells}\n\
             (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x (float n) 0.0))))\nn)"
        );
        let evening = Evening {
            hangs: k as usize % 2 * 2,
            waits: k % 8 < 4,
            draws: Some(Slow {
                takes: Duration::from_millis(12),
                seldom: [30, 65, 80][k as usize % 3],
                ..Slow::default()
            }),
            in_one: 2,
            ..Evening::of(&text, k, 240)
        };
        let evening = evening.plays(&text);
        took += evening.of_main;
        waited += evening.ticks.len() - evening.of_main;
    }
    assert!(took > 100 && waited > 100, "{took} {waited}");
}

/// LAG-10, LAG-34 with ZS-10: also where a picture is seen as soon as it is there, and the next one begins at once.
#[test]
fn also_where_there_is_time_for_a_picture() {
    let (mut seed, mut took, mut swapped) = (128_700, 0, 0);
    for k in 0..MORE * 90 {
        if k >= 90 && took > 1000 {
            break;
        }
        let text = program(&mut seed);
        let versions = match k % 3 {
            2 => vec![(20, text.replacen("* 1000.0", "* 10.0", 2), true)],
            _ => Vec::new(),
        };
        let evening = Evening {
            hangs: k as usize % 2 * 5,
            waits: true,
            versions,
            ..Evening::of(&text, k, 160)
        };
        let evening = evening.plays(&text);
        (took, swapped) = (took + evening.of_main, swapped + evening.swapped);
    }
    assert!(took > 1000 && swapped > 20, "{took} {swapped}");
}

/// LAG-02, LAG-27: also where the computer hangs again and again. What goes on beside the others does not stand still.
#[test]
fn also_where_the_computer_stands_still() {
    let (mut seed, mut took, mut stood) = (34, 0, 0);
    for k in 0..MORE * 60 {
        if k >= 60 && took > 1000 {
            break;
        }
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
    for k in 0..MORE * 60 {
        if k >= 60 && took > 1000 {
            break;
        }
        let text = program(&mut seed);
        // It holds more than the engine counts.
        let stops = "(let [t (+ (prev t 0) 1)] (count (range (if (> t 40) 1000000000 t))))]";
        let text = format!("{} {stops}", text.strip_suffix(']').unwrap());
        let evening = Evening {
            stops: true,
            // However few ticks `main` gets on a computer that is busy, the program ends.
            ..Evening::of(&text, k, 20_000)
        };
        let evening = evening.plays(&text);
        assert_eq!(evening.ticks.len(), 40);
        took += evening.took;
    }
    assert!(took > 1000, "{took}");
}

/// ZS-10: the same where it is a tick of an island at which it does.
#[test]
fn also_where_an_island_stops_the_engine() {
    let (mut seed, mut took) = (12_870, 0);
    for k in 0..MORE * 60 {
        if k >= 60 && took > 100 {
            break;
        }
        let text = program(&mut seed);
        // Each with the tick of `show` in which its tick begins that stops the engine.
        let clocks = [
            ("60", 18),
            ("50", 21),
            ("120", 9),
            ("7", 154),
            (":display", 18),
        ];
        let (clock, stops_at) = clocks[next(&mut seed, 5)];
        let stops = format!(
            "(defisland stops :tick {clock} :out [(n Int :init 0)] \
             (let [t (+ (prev t 0) 1)] (send (count (range (if (> t 9) 1000000000 t))) -> n)))\n"
        );
        let text = stops + &text;
        let evening = Evening {
            stops_beside: true,
            waits: k % 2 == 0,
            panics_at: (k % 3 == 0).then_some(stops_at),
            ..Evening::of(&text, k, 400)
        };
        took += evening.plays(&text).of_main;
    }
    assert!(took > 100, "{took}");
}

/// ZS-10, LAG-29: an evening that ends while an island is busy has what this has yet to begin before the end, too, and
/// nothing behind that. Here such a tick stops the engine, in the evening as in the rehearsal of its recording.
#[test]
fn an_evening_ends_with_all_that_is_due_before() {
    // With a tick of `main` for two of `show`, or with two for one: then the end can be in the middle of one of `show`.
    let shows = "(Venue F (Output wall :display 1 :rate 240))\n\
                 (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x 0.0 0.0))))\n";
    for is_quick in [false, true] {
        let (mut took, mut seed) = ([0; 2], 0);
        while seed < 40 || took.iter().any(|&took| took < 10) {
            assert!(seed < 40 * MORE, "{took:?}");
            let ends = 2 + 2 * (seed % 4);
            // Whether it is known before how many ticks of `main` anyone wants, or shows only with the one behind them.
            let says_so = seed / 4 % 2 == 0;
            let wants = match is_quick {
                true => 2 * ends as usize - 1,
                false => ends as usize / 2,
            };
            // With the last tick of the island before the end, and with the one behind that.
            for stops_at in [ends, ends + 1] {
                let text = format!(
                    "(Control regler :default 0)\n{}\
                     (defisland a :tick 120 :out [(n Float :init 0.0)]\n  \
                     (let [t (+ (prev t 0) 1) s (fold 0.0 (range 400) (fn [a k] (+ (* a 0.5) (sin (float k)))))]\n    \
                     (send (+ s (float (count (range (if (< t {stops_at}) t 2000000000))))) -> n)))\n(port a n)",
                    if is_quick { shows } else { "" }
                );
                let mut evening = Evening {
                    wants,
                    says_so,
                    in_one: 2,
                    ..Evening::of(
                        &text,
                        seed,
                        if is_quick || says_so { 2 * ends } else { ends },
                    )
                };
                // The island computes beside the others, and `main` does not, whose ticks take less long: on a slow computer the
                // border has to lie higher for that.
                let higher = if seed < 40 { 0 } else { seed / 8 % 6 };
                let blocks = Blocks {
                    threads: 3,
                    apart: Duration::from_micros(20 << higher),
                    ..Blocks::NONE
                };
                let played = play_in_blocks(&Program::new(&text), blocks, &mut evening);
                evening.writes();
                // Where a tick of `main` has taken long the next one is due behind the end, and a rehearsal goes on until then.
                if evening.of_main > 0 {
                    continue;
                }
                let record = &evening.record;
                let rehearsed = run(&Program::new(record), &Recording::of_block(record, wants));
                let [played, rehearsed] =
                    [played, rehearsed].map(|of| matches!(of, Outcome::Stop { .. }));
                assert_eq!(played, rehearsed, "{wants}\n{record}");
                took[usize::from(says_so)] += evening.took;
            }
            seed += 1;
        }
    }
}

/// ZS-10, LAG-11: so does one that is to have only so many ticks of `main`, also where the computer stands still before it ends.
#[test]
fn also_where_the_computer_has_stood_still() {
    let mut stopped = [0; 2];
    for seed in 0..400 {
        let wants = 1 + seed as usize % 5;
        // The end can lie many ticks of the island behind the last one of `main` before the computer stands still.
        let (rate, stops_at) = ([60, 120, 240][seed as usize / 5 % 3], 1 + seed / 15);
        let text = format!(
            "(Control regler :default 0)\n\
             (defisland a :tick {rate} :out [(n Int :init 0)]\n  \
             (let [t (+ (prev t 0) 1)] (send (count (range (if (< t {stops_at}) t 2000000000))) -> n)))\n(port a n)"
        );
        let mut evening = Evening {
            wants,
            says_so: true,
            hangs: 40,
            in_one: 2,
            ..Evening::of(&text, seed, 1_000)
        };
        let played = play(&Program::new(&text), None, &mut evening);
        evening.writes();
        let record = &evening.record;
        let rehearsed = run(&Program::new(record), &Recording::of_block(record, wants));
        let [played, rehearsed] = [played, rehearsed].map(|of| matches!(of, Outcome::Stop { .. }));
        assert_eq!(played, rehearsed, "{wants}\n{record}");
        assert!(played || evening.ticks.len() == wants, "{record}");
        stopped[usize::from(played)] += usize::from(evening.stood > 0);
    }
    assert!(stopped.iter().all(|&of| of > 40), "{stopped:?}");
}

/// Who ends a show does not wait for an island that has much to catch up with ([`Host::waits_at_the_end`]).
#[test]
fn the_end_waits_for_an_island_only_so_long() {
    let work = "(fold 0.0 (range 400) (fn [a k] (+ (* a 0.5) (sin (float k)))))";
    let text = format!(
        "(Control regler :default 0)\n(OscOut q :address \"127.0.0.1\" :port 9000)\n\
         (defisland a :tick 120 :max-catchup 1.0 :out [(o (Events OscMessage) :to q)]\n  \
         (let [t (+ (prev t 0) 1)] (send (osc \"/a\" t {work}) -> o)))\n1"
    );
    // How many messages leave at the end: one of the tick that computes then, and those of the ticks behind it.
    let mut seed = 0;
    loop {
        let [all, none] = [Duration::MAX, Duration::ZERO].map(|lasts| {
            let mut evening = Evening {
                lasts,
                ..Evening::of(&text, seed, 60)
            };
            let blocks = Blocks {
                threads: 3,
                apart: Duration::ZERO,
                ..Blocks::NONE
            };
            let played = play_in_blocks(&Program::new(&text), blocks, &mut evening);
            assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
            evening.left.len() - evening.left_before
        });
        assert!(none <= 2, "{none}");
        if all > 2 {
            break;
        }
        seed += 1;
        assert!(seed < 40 * MORE, "{all}");
    }
}

/// Someone who presses Panic and brings another version, both for the same tick of `show`.
struct Pressed {
    at: u64,
    /// For so long the computer hangs just before that.
    hangs: Duration,
    version: Option<String>,
    k: u64,
    taken: usize,
    put_out: Vec<bool>,
}

impl Host for Pressed {
    fn begins(&mut self, _: &[Finding]) {}

    fn is_late(&mut self, k: u64) -> Duration {
        match k == self.at {
            true => self.hangs,
            false => Duration::ZERO,
        }
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.k = k;
        let presses = k >= self.at && self.taken == 0;
        let come = presses.then(|| Incoming::Line("(Panic)".to_string()));
        (k < 200).then(|| come.into_iter().collect())
    }

    fn changes(&mut self) -> Option<New> {
        let text = self.version.take_if(|_| self.k + 1 == self.at)?;
        Some(New {
            text,
            confirm: false,
        })
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, judged: Result<(), &'static str>) {
        self.taken += usize::from(judged.is_ok());
    }

    fn puts_out(&mut self, is_dark: bool) {
        self.put_out.push(is_dark);
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// CUE-49: whoever presses Panic in the tick of `show` in which a version is to come sees black, behind the change as well as
/// where the engine stops before that at a tick of the version that plays.
#[test]
fn panic_counts_where_a_version_comes_in_the_same_tick() {
    // A screen on which a tick of `main` lies between two of `show`, and an island that stops the engine before that.
    let text = |rate: u64, at: u64| {
        format!(
            "(Venue F (Output wall :display 1 :rate {rate}))\n\
             (defisland late :tick 240 :max-catchup 0.0 :out [(n Int :init 0)] (send 1 -> n))\n\
             (defisland stops :tick 120 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] \
             (send (count (range (if (> t {at}) 1000000000 1))) -> n)))\n\
             (output wall (fill (pixels 1 1) (rgb 1.0 1.0 (float (+ (port late n) (port stops n))))))"
        )
    };
    let evenings = (7..12).flat_map(|at| [at, 500].map(|stops| (at, stops, 100, 0)));
    // The computer hangs between two ticks of `main`. The island catches up what was due then, and stops before the tick of
    // `show` for which someone presses it.
    for (at, stops, rate, hangs) in evenings.chain([(9, 9, 19, 30), (9, 500, 19, 30)]) {
        let mut pressed = Pressed {
            at,
            hangs: Duration::from_millis(hangs),
            version: Some(text(rate, 400)),
            k: 0,
            taken: 0,
            put_out: Vec::new(),
        };
        let played = play(&Program::new(&text(rate, stops)), None, &mut pressed);
        let has_stopped = matches!(played, Outcome::Stop { .. });
        assert_eq!(has_stopped, stops == at, "{at} {played:?}");
        // Where the version comes, it stays black, and nobody hears it twice.
        assert_eq!(pressed.version, None);
        assert_eq!(
            (pressed.taken, pressed.put_out),
            (1, vec![true]),
            "{at} {hangs}"
        );
    }
}

/// LAG-12, SWAP-01: a tick that has begun belongs to its version, and the swap waits for it.
#[test]
fn also_over_a_swap() {
    let (mut seed, mut took, mut swapped) = (12, 0, 0);
    for k in 0..MORE * 60 {
        if k >= 60 && took > 1000 {
            break;
        }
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

/// LAG-10, LAG-12: while another version comes nobody waits, neither for the last picture of the one before nor for the first
/// one of its own.
#[test]
fn a_change_holds_up_nobody() {
    // With one processor everyone waits for the picture.
    if std::thread::available_parallelism().is_ok_and(|of| of.get() < 2) {
        return;
    }
    let island = "(defisland quick :tick 120 :out [(n Int :init 0)] (send (+ (prev (port quick n) 0) 1) -> n))\n";
    // They come at another moment of the picture each time.
    let versions = (1..16).map(|k| {
        let text = format!("{island}(* (fill (pixels 5 3) (float (port quick n))) {k}.0)");
        (1400 - 83 * k, text, false)
    });
    // One between them loses what the island has counted, so it does not come. Nobody waits for that either.
    let mut versions: Vec<_> = versions.collect();
    versions[7].1 = "[0]".to_string();
    let beside = Beside {
        ticks: 20,
        ..Beside::default()
    };
    // The first one of all draws nothing, for everyone waits for that.
    let text = format!("{island}(port quick n)");
    let evening = Evening {
        versions,
        until_they_came: true,
        draws: Some(Slow {
            takes: Duration::from_millis(4),
            beside: Some(beside.clone()),
            ..Slow::default()
        }),
        ..Evening::of(&text, 7, 1500)
    };
    let evening = evening.plays(&text);
    let [rasters, alone] = [&beside.rasters, &beside.alone].map(|of| of.load(Ordering::Relaxed));
    assert_eq!((evening.swapped, evening.lost), (14, 1));
    assert_eq!((evening.stood, alone), (0, 0));
    assert!(rasters > 40, "{rasters}");
}

/// The same where a version is the first one that needs the time of day: its trial knows that, too, though nobody has told it to
/// the version before.
#[test]
fn a_version_that_needs_the_time_of_day_comes() {
    let text = |hour: &str| {
        format!(
            "(defisland quick :tick 120 :out [(n Int :init 0)] (send (+ (prev (port quick n) 0) 1) -> n))\n\
             (* (fill (pixels 5 3) (float (port quick n))) (float {hour}))"
        )
    };
    for k in 0..20 {
        // No recording of two versions holds the time of day yet (#810), so nothing is computed once more here.
        let mut evening = Evening {
            versions: vec![(30 + k % 5, text("wall-clock.time.hour"), false)],
            until_they_came: true,
            waits: true,
            draws: Some(Slow {
                takes: Duration::from_millis(4),
                ..Slow::default()
            }),
            ..Evening::of(&text("1"), k, 80)
        };
        evening.plays_once(&text("1"));
        assert_eq!(evening.swapped, 1, "{k}");
    }
}

/// The same where the engine stops at the first tick of a version: that does not come, and the one before goes on as if nobody
/// had changed anything.
#[test]
fn a_version_that_stops_does_not_come() {
    let (mut seed, mut took, mut kept) = (1292, 0, 0);
    for k in 0..MORE * 20 {
        if k >= 20 && took > 300 {
            break;
        }
        let text = program(&mut seed);
        // It holds more than the engine counts.
        let stops = "(count (range (if (> (count (range 3)) 2) 1000000000 1)))]";
        let stops = format!("{} {stops}", text.strip_suffix(']').unwrap());
        let evening = Evening {
            versions: vec![(60, stops.clone(), true), (20, stops, true)],
            stops_later: true,
            ..Evening::of(&text, k, 200)
        };
        let evening = evening.plays(&text);
        (took, kept) = (took + evening.took, kept + evening.kept);
        assert_eq!((evening.swapped, evening.stood), (0, 0));
    }
    assert!(took > 300 && kept > 20, "{took} {kept}");
}

/// The same where it stops only later, behind its trial: it does not come if that is at its first tick, and else the program
/// stops there.
#[test]
fn also_where_a_version_stops_behind_its_trial() {
    let (mut seed, mut swapped, mut kept) = (12_920, 0, 0);
    for k in 0..MORE * 200 {
        if k >= 200 && swapped > 20 && kept > 20 {
            break;
        }
        let text = program(&mut seed);
        let from = 21 + next(&mut seed, 60);
        // It holds more than the engine counts.
        let stops =
            format!("(count (range (if (> (* 120.0 (seconds now)) {from}.0) 1000000000 1)))]");
        let stops = format!("{} {stops}", text.strip_suffix(']').unwrap());
        let evening = Evening {
            versions: vec![(20, stops, true)],
            stops_beside: true,
            stops_later: true,
            ..Evening::of(&text, k, 120)
        };
        let evening = evening.plays(&text);
        (swapped, kept) = (swapped + evening.swapped, kept + evening.kept);
    }
    assert!(swapped > 20 && kept > 20, "{swapped} {kept}");
}

/// The same where it stops for what an island holds that computes nearly always. Its trial does not know that, and takes nothing
/// else in its place: a version that stops does not come, and one that would stop only in the beginning does. The island beside
/// it has gone on with that version by then, and does so with the one before.
#[test]
fn what_a_slow_island_holds_decides_whether_a_version_comes() {
    // It holds more than the engine counts.
    let slow = |stops: &str| {
        format!(
            "(Control regler :default 0)\n\
             (defisland quick :tick 60 :out [(n Int :init 0)] (send (+ (prev (port quick n) 0) 1) -> n))\n\
             (defisland slow :tick 60 :out [(n Int :init 0)]\n  \
             (let [c (+ (prev c 0) 1) h (fold 0.0 (range 2000) (fn [a k] (+ (* a 0.5) (sin (float k)))))]\n    \
             (send (+ c (int h) (count (range (if {stops} 1000000000 1)))) -> n)))\n[(port quick n) (port slow n)]"
        )
    };
    let text = slow("false");
    for (k, stops) in [
        (0, "(> c 2)"),
        (1, "(< c 3)"),
        (2, "(> c 2)"),
        (3, "(< c 3)"),
    ] {
        let evening = Evening {
            versions: vec![(300, slow(stops), true)],
            until_they_came: true,
            stops_later: true,
            waits: k > 1,
            until_took: 4,
            ..Evening::of(&text, k, 400)
        };
        let evening = evening.plays(&text);
        let comes = usize::from(stops == "(< c 3)");
        assert_eq!((evening.swapped, evening.kept), (comes, 1 - comes));
        assert!(evening.took > 3, "{}", evening.took);
    }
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
    for k in 0..240 {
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

/// LAG-08, LAG-12: where a picture makes way for a version in a gap, each tick that was due before it ends belongs to the
/// version before, also where it ends in the middle of a tick of `show`.
#[test]
fn a_version_behind_a_picture_in_a_gap_loses_no_tick() {
    let (mut seed, mut swapped, mut drew) = (12, 0, 0);
    let mut counts = || {
        let mut island = |k: usize| {
            let (clock, other) = ([3, 7, 10, 20][next(&mut seed, 4)], next(&mut seed, 3));
            format!(
                "(defisland i{k} :tick {clock} :out [(n Int :init 0) (m Int :init 0)] \
                 (send (let [c (+ (prev c 0) 1)] c) -> n) (send (port i{other} n) -> m))\n"
            )
        };
        let islands: String = (0..3).map(&mut island).collect();
        // Nothing tries a version with a microphone beside a picture, so it is there while one computes.
        islands
            + "(AudioIn mic)\n(defisland hears :tick 600 :block 10 :out [(x Float :init 0.0)] (send (port mic audio) -> x))\n\
               (Venue F (Output wall :display 1))\n\
               (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x (float (port i0 n)) 0.0))))\n\
               [(port i0 n) (port i1 n) (port i2 n) (port i0 m) (port i1 m) (port i2 m)]"
    };
    for k in 0..10 {
        let old = counts();
        let versions = (1..12).rev().map(|n| (n * 45 + k % 7, counts(), true));
        // Each picture ends in the middle of a tick of `show`: the first one behind a gap that begins beside it.
        let evening = Evening {
            versions: versions.collect(),
            hangs: 30,
            lingers: Duration::from_millis(3),
            draws: Some(Slow {
                beside: Some(Beside {
                    ticks: 1 + k % 5,
                    at_most: Some(Duration::from_millis(30)),
                    ..Beside::default()
                }),
                ..Slow::default()
            }),
            ..Evening::of(&old, k, 640)
        };
        let evening = evening.plays(&old);
        (swapped, drew) = (swapped + evening.swapped, drew + evening.drew);
    }
    assert!(swapped > 20 && drew > 100, "{swapped} {drew}");
}

/// ISLAND-04, LAG-12: an island that has not kept up can compute its last tick of the version before for later than others send
/// something in the new one, and what leaves first arrives first.
#[test]
fn messages_arrive_in_their_order_over_a_swap() {
    let (mut seed, mut swapped, mut behind) = (240, 0, 0);
    for k in 0..60 {
        let text = program(&mut seed);
        let (islands, reads) = text.rsplit_once("\n[").unwrap();
        // Each message says which version sends it.
        let version = |n: u64| {
            let islands = islands.replace("(osc \"/", &format!("(osc \"/v{n}/"));
            format!(
                "{islands}\n(Venue F (Output wall :display 1 :rate 240))\n(let [n (port i0 n)]\n\
                 (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x (float n) 0.0))))\n[n {reads})"
            )
        };
        let old = version(0);
        let versions = (1..12).rev().map(|n| (n * 20 + k % 7, version(n), true));
        let evening = Evening {
            hangs: k as usize % 2 * 5,
            versions: versions.collect(),
            in_one: 2,
            ..Evening::of(&old, k, 260)
        };
        let evening = evening.plays(&old);
        swapped += evening.swapped;
        let mut now = 0;
        for (_, message) in &evening.left {
            let message = format!("{message:?}");
            let (_, of) = message.split_once("\"/v").unwrap();
            let of: usize = of.split_once('/').unwrap().0.parse().unwrap();
            behind += usize::from(of < now);
            now = now.max(of);
        }
    }
    assert!(swapped > 200 && behind > 20, "{swapped} {behind}");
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
    let evening = Evening {
        until_took: 101,
        ..Evening::of(&text, 3, 600)
    };
    let evening = evening.plays(&text);
    assert!(evening.took > 100, "{}", evening.took);
    let places: Vec<usize> = text.match_indices("(states").map(|of| of.0).collect();
    assert!(
        evening.seen.iter().all(|of| *of == places),
        "{:?}",
        evening.seen
    );
    assert_eq!(evening.seen.len(), evening.ticks.len());
}

/// What the expressions of an island give is known behind each of its ticks, also where one has begun and ended while all
/// others were in the same tick of `show`.
#[test]
fn what_was_seen_once_is_seen_from_then_on() {
    let island = |(name, rate): &(&str, u64)| {
        format!(
            "(defisland {name} :tick {rate} :out [(n Int :init 0)]\n  (let [c (+ (prev c 0) 1)] (send c -> n)))\n"
        )
    };
    let text = format!(
        "(Control regler :default 0)\n{}(let [c (+ (prev c 0) 1)] (+ c (port a n) (port b n) (port c n)))",
        [("a", 120), ("b", 60), ("c", 30)]
            .iter()
            .map(island)
            .collect::<String>()
    );
    let (mut took, mut looked) = (0, 0);
    for seed in 0..MORE * 60 {
        if seed >= 60 && took > 500 && looked > 500 {
            break;
        }
        let mut evening = Evening::of(&text, seed, 40 + seed % 60);
        evening.watches = true;
        evening.waits = seed % 2 == 0;
        let evening = evening.plays(&text);
        (took, looked) = (took + evening.took, looked + evening.looked);
    }
    assert!(took > 500 && looked > 500, "{took} {looked}");
}

/// Someone who wants to see what the expressions give and cost, and what that was behind each tick, until enough ticks have
/// taken long, or for a few minutes: how long each takes nobody knows.
struct Looks {
    begun: Instant,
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
        (self.took < 40 && self.begun.elapsed() < Duration::from_secs(300)).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn took(&mut self, _: u64, line: &str) {
        // `main` goes on beside the others, too, and on a computer that is busy far more often.
        self.took += usize::from(line.starts_with("slow "));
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
    let mut looks = Looks {
        begun: Instant::now(),
        ticks: 0,
        took: 0,
        values: Vec::new(),
        costs: Vec::new(),
    };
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
    /// Which islands have computed beside the others, one after another, and from which tick of `show` to which.
    took: Vec<(String, Range<u64>)>,
    /// How often someone has stood still.
    stood: usize,
}

impl Now {
    fn new(until: fn(&Now) -> bool) -> Now {
        Now {
            until,
            holds: false,
            begun: Instant::now(),
            ticks: 0,
            at: Vec::new(),
            beside: Vec::new(),
            took: Vec::new(),
            stood: 0,
        }
    }

    /// How many ticks of this island have computed for long.
    fn long_ones(&self, island: &str) -> usize {
        self.took.iter().filter(|of| of.0 == island).count()
    }

    /// In how many ticks of `show` ticks of this island have ended while this one of `main` computed.
    fn ended_beside(&self, island: &str, picture: &Range<u64>) -> usize {
        let ends = self.took.iter().filter(|of| of.0 == island);
        let ends = ends.map(|of| of.1.end);
        let ends: BTreeSet<u64> = ends
            .filter(|end| (picture.start + 1..picture.end).contains(end))
            .collect();
        ends.len()
    }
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

    fn runs_like(&mut self, _: u64, line: &str) {
        self.stood += usize::from(line.contains(":stands "));
    }

    fn took(&mut self, k: u64, line: &str) {
        let (who, _) = line.split_once(" :takes ").expect("it says how long");
        let (now, _) = *self.at.last().expect("a tick of `show` has begun");
        self.took.push((who.to_string(), k..now));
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
    let mut now = Now::new(|now| now.beside.iter().any(|&ticks| ticks > 1));
    let played = play(&Program::new(text), None, &mut now);
    assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
    assert!(now.holds, "{:?}", now.beside);
}

/// LAG-10: also with two processors an island whose ticks go on beside the others does not wait for the picture.
#[test]
fn an_island_does_not_wait_for_a_picture_with_two_processors() {
    let long = |count: usize| {
        format!("(fold 0.0 (range {count}) (fn [a k] (+ (* a (random)) (sin (float k)))))")
    };
    let slow = format!(
        "(defisland slow :tick 120 :out [(x Float :init 0.0)] (send {} -> x))",
        long(2_000)
    );
    let text = format!(
        "{slow}\n[{} (port slow x)]",
        [long(240_000).as_str(); 4].join(" ")
    );
    // Were its ticks to wait for a picture, they would all end after it.
    let mut now = Now::new(|now| {
        let pictures = now.took.iter().filter(|of| of.0 == "main");
        let beside = pictures.map(|of| now.ended_beside("slow", &of.1));
        beside.filter(|&ends| ends > 2).count() > 1
    });
    // However fast the computer is, all go on beside each other.
    let blocks = Blocks {
        threads: 2,
        apart: Duration::ZERO,
        ..Blocks::default()
    };
    let played = play_in_blocks(&Program::new(&text), blocks, &mut now);
    assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
    assert!(now.holds, "{} {:?}", now.ticks, now.took);
}

/// A sum whose steps are computed one after the other.
const SUM: &str = "(fold 0.0 (range 30000) (fn [a k] (+ (* a (random)) (sin (float k)))))";

/// Something that takes at least about this long here: how many of these sums that needs depends on the computer, and more
/// on how the engine is built.
fn something_for(time: Duration) -> String {
    const TICKS: usize = 20;
    let begun = Instant::now();
    let ran = run(&Program::new(SUM), &Recording::ticks(TICKS));
    assert!(matches!(ran, Outcome::Values { .. }), "{ran:?}");
    let sums = (TICKS as f64 * time.as_secs_f64() / begun.elapsed().as_secs_f64()).ceil();
    format!("(+ 0.0 {})", vec![SUM; sums as usize].join(" "))
}

/// LAG-10: also where a long picture begins in the tick of `show` in which a short one has begun.
#[test]
fn a_long_picture_behind_a_short_one_holds_up_nobody() {
    // For one that takes less than four times `apart` the others wait.
    let long = something_for(16 * Blocks::default().apart);
    let text = format!(
        "(Venue F (Output wall :display 1 :rate 144))
(defisland quick :tick 120 :out [(n Int :init 0)] (send (+ (prev (port quick n) 0) 1) -> n))
(let [c (+ (prev c 0) 1)
  h (if (= 0 (mod c 2)) {long} 0.0)]
  (output wall (generate (pixels 2 1) (fn [p] (rgb p.uv.x 0.0 0.0))))
  [(int h) (port quick n)])"
    );
    let mut now = Now::new(|now| {
        let pictures = now.long_ones("main");
        pictures > 10 && 3 * now.stood < pictures
    });
    let played = play(&Program::new(&text), None, &mut now);
    assert!(matches!(played, Outcome::Values { .. }), "{played:?}");
    assert!(now.holds, "{} {}", now.long_ones("main"), now.stood);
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
