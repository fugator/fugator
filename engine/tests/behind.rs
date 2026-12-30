//! A computer that does not keep up with a performance (68-lag): ticks are left out, the recording knows which, and the show
//! does not fall back more and more. What a program gives is not stated here (AGENTS.md rule 30).

use std::ops::ControlFlow;
use std::time::Duration;

use fugator::behind::{Beat, Behind};
use fugator::play::{
    Change, Contents, Host, Incoming, New, Peripheral, begins_at, play, script_line, swap_line,
};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

const SIZE: Size = Size::Of(3, 2);

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// A computer whose time goes on with what it computes.
struct Slow<'l> {
    /// How long each tick of `main` takes it, by its number.
    takes: &'l dyn Fn(usize) -> Duration,
    /// When something else holds the computer up, and for how long; the last one first.
    hangs: Vec<[Duration; 2]>,
    /// How many seconds of the show there are.
    seconds: u64,
    lines: &'l [(u64, &'l str)],
    /// The versions to come, the last one first, each with the time at which it is saved.
    versions: Vec<(Duration, &'l str)>,
    /// From when on the screen of which output shows how many pictures a second; none is there before.
    screens: &'l [(Duration, &'l str, Option<&'l str>)],
    /// What time it is, counted from the begin of the show.
    now: Duration,
    /// The next tick of `show`.
    next: u64,
    comes: Option<&'l str>,
    files: Vec<Incoming>,
    record: String,
    ticks: Vec<Tick>,
    /// When each tick of `main` was given, and how late that was.
    given: Vec<Duration>,
    late: Vec<Duration>,
    lies: Duration,
    stood: usize,
    swaps: usize,
    /// What was said of the islands, each time with the time of the show.
    said: Vec<(Duration, Says)>,
}

#[derive(Debug, PartialEq)]
enum Says {
    Behind(Behind),
    KeepsUp(String),
}

impl<'l> Slow<'l> {
    fn new(text: &str, takes: &'l dyn Fn(usize) -> Duration, seconds: u64) -> Self {
        Slow {
            takes,
            hangs: Vec::new(),
            seconds,
            lines: &[],
            versions: Vec::new(),
            screens: &[],
            now: Duration::ZERO,
            next: 0,
            comes: None,
            files: Vec::new(),
            record: format!("{text}\n"),
            ticks: Vec::new(),
            given: Vec::new(),
            late: Vec::new(),
            lies: Duration::ZERO,
            stood: 0,
            swaps: 0,
            said: Vec::new(),
        }
    }

    fn plays(mut self, text: &str) -> Self {
        let program = Program { text, size: SIZE };
        let outcome = play(&program, None, &mut self);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        self
    }

    /// The recording gives the same ticks.
    fn is_recorded(&self) {
        let text = &self.record;
        let again = Recording::of_block(text, self.ticks.len());
        let again = run(&Program { text, size: SIZE }, &again);
        let Outcome::Values { ticks, .. } = again else {
            panic!("{again:?}\n{text}");
        };
        assert!(ticks == self.ticks, "{text}");
    }
}

impl Host for Slow<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    fn is_late(&mut self, k: u64) -> Duration {
        // It waits for a tick that is not to begin yet.
        self.now = self.now.max(begins_at(k));
        if let Some([_, lasts]) = self.hangs.pop_if(|of| of[0] <= self.now) {
            self.now += lasts;
        }
        self.now - begins_at(k)
    }

    fn shows(&mut self, output: &str) -> Option<String> {
        let mut said = self.screens.iter().rev();
        let last = said.find(|&&(from, of, _)| from <= self.now && of == output);
        last?.2.map(str::to_string)
    }

    fn waits(&mut self, until: Duration) {
        self.now = self.now.max(until);
    }

    fn runs_like(&mut self, k: u64, line: &str) {
        self.stood += usize::from(line.contains(":stands"));
        self.record += &(script_line(k, line).unwrap() + "\n");
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let from = std::mem::replace(&mut self.next, k + 1);
        let now = self.lines.iter().filter(|of| (from..=k).contains(&of.0));
        let now = now.map(|of| Incoming::Line(of.1.to_string()));
        (begins_at(k) < Duration::from_secs(self.seconds)).then(|| now.collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        judged.unwrap();
        self.record += &(script_line(k, line).unwrap() + "\n");
    }

    fn lies(&mut self, at: Duration, _: Duration) {
        self.lies = at;
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.now += (self.takes)(self.ticks.len());
        self.given.push(self.now);
        self.late.push(self.now - self.lies);
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn loads(&mut self, sources: &[Peripheral]) {
        let file = |of: &Peripheral| {
            let contents = Contents {
                bytes: Ok(b"what stands there".to_vec()),
                before: None,
                is_whole: true,
            };
            Incoming::File(of.name.clone(), contents)
        };
        self.files = sources.iter().map(file).collect();
    }

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        Some(std::mem::take(&mut self.files))
    }

    fn changes(&mut self) -> Option<New> {
        let now = self.now;
        let (_, text) = self.versions.pop_if(|(from, _)| *from <= now)?;
        self.comes = Some(text);
        let text = text.to_string();
        Some(New {
            text,
            confirm: true,
        })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        let text = self.comes.take().unwrap();
        let Change::Swapped { after } = change else {
            panic!("{change:?}: {text}");
        };
        self.swaps += 1;
        self.record += &format!("{}\n{text}\n", swap_line(after, true));
    }

    fn is_behind(&mut self, of: Behind) {
        self.said.push((self.now, Says::Behind(of)));
    }

    fn is_behind_no_more(&mut self, island: &str) {
        self.said
            .push((self.now, Says::KeepsUp(island.to_string())));
    }
}

/// Programs that hear and show in which ticks they compute, each with the version that comes later.
const PROGRAMS: &[[&str; 2]] = &[
    [
        "(let [n (+ (prev n 0) 1)] [(float n) (seconds now) (seconds tick-dt) (random)])",
        "(let [n (+ (prev n 0) 1)] [(float n) (seconds now) (random)])",
    ],
    [
        "(defisland a :tick 120 :out [(n Int :init 0) (e (Events Int))]\n  (let [n (+ (prev n 0) 1)] (send n -> n) (send n -> e)))\n[(port a n) (count (port a e))]",
        "(defisland a :tick 50 :max-catchup 0 :out [(n Int :init 0) (e (Events Int))]\n  (let [n (+ (prev n 0) 1)] (send n -> n) (send n -> e)))\n[(port a n) (count (port a e))]",
    ],
    [
        "(defisland a :tick (block 4 :of 480) :max-catchup 0.2 :out [(n Int :init 0)] (let [n (+ (prev n 0) 1)] (send n -> n)))\n(defisland b :tick 30 :replicate :exact :out [(x Float :init 0.0)] (send (seconds tick-dt) -> x))\n[(float (port a n)) (port b x)]",
        "(defisland b :tick 60 :replicate :exact :out [(x Float :init 0.0)] (send (seconds tick-dt) -> x))\n[(port b x) (seconds (time-true true))]",
    ],
];

/// One to which something comes in.
const HEARS: &str = "(Control k :default 0.5)\n(Trigger t)\n(File x :file \"x.txt\" :type String :else \"\")\n(let [n (+ (prev n 0) (count (port show t)))]\n  [(control k) (float n) (smooth (control k) 0.1) (if (= (file x) \"\") 0.0 1.0)])";

const LINES: &[(u64, &str)] = &[
    (1, "k 0.25"),
    (3, "t"),
    (40, "k 0.75"),
    (41, "t"),
    (90, "t"),
];

/// How long the ticks of `main` take: always the same, a hang now and then, and a computer that is too slow for a while.
const TAKES: &[fn(usize) -> Duration] = &[
    |_| ms(5),
    |_| ms(17),
    |_| ms(38),
    |_| ms(260),
    |n| ms(if n % 20 == 7 { 400 } else { 1 }),
    |n| ms(if n % 9 < 4 { 45 } else { 3 }),
    |n| Duration::from_micros((n as u64 * 7_919) % 60_000),
];

/// LAG-27, LAG-29: the recording says when the computer stood still, so a rehearsal leaves out the same ticks, over a swap
/// (LAG-12), too.
#[test]
fn what_a_slow_computer_plays_its_recording_gives() {
    let (mut stood, mut swaps) = (0, 0);
    for &[text, later] in PROGRAMS {
        for (takes, how) in TAKES.iter().enumerate() {
            for saved in [None, Some(ms(100)), Some(ms(700))] {
                let mut slow = Slow::new(text, how, 2);
                slow.versions = saved.iter().map(|&at| (at, later)).collect();
                let slow = slow.plays(text);
                slow.is_recorded();
                assert_eq!(slow.stood > 0, takes > 0, "{takes}: {}", slow.record);
                assert_eq!(slow.swaps, usize::from(saved.is_some()));
                (stood, swaps) = (stood + slow.stood, swaps + slow.swaps);
            }
        }
    }
    assert!(stood > 1000 && swaps > 40, "{stood} {swaps}");
    for takes in TAKES {
        let mut slow = Slow::new(HEARS, takes, 2);
        slow.lines = LINES;
        slow.plays(HEARS).is_recorded();
    }
}

/// STORE-20, LAG-12: what stands in the file of a later version is there with its first tick, however late that is computed.
#[test]
fn a_later_version_has_read_its_file_before_its_first_tick() {
    let later = "(File x :file \"x.txt\" :type String :else \"\")\n(let [n (+ (prev n 0) 1)] (str n (file x)))";
    for takes in TAKES {
        for saved in [ms(100), ms(700)] {
            let mut slow = Slow::new("0", takes, 2);
            slow.versions = vec![(saved, later)];
            let slow = slow.plays("0");
            assert_eq!(slow.swaps, 1);
            let values = slow.ticks.iter().filter_map(|of| of.value.as_ref());
            let has_read = |value: &Value| match value {
                Value::String(text) => Some(text.ends_with("there")),
                _ => None,
            };
            let mut of_the_later = values.filter_map(has_read).peekable();
            assert!(of_the_later.peek().is_some() && of_the_later.all(|is| is));
        }
    }
}

/// With so many pictures a second. Whatever an island has sent `main` counts, and what it said last.
fn counting(rate: &str, more: &str) -> String {
    format!(
        "(Venue F (Output wall :display 1 :rate {rate}))\n\
         (output wall (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))\n\
         (defisland a :tick 120 :out [(n Int :init 0) (e (Events Int))]\n  \
           (let [n (+ (prev n 0) 1)] (send n -> n) (send n -> e)))\n\
         (let [all (+ (prev all 0) (count (port a e)))]\n  \
           [(port a n) all{more}])"
    )
}

/// ISLAND-05, LAG-10: also where the computer hangs in the one tick of a clock that is so slow that its next one comes
/// seconds later, each event is read once.
#[test]
fn a_slow_island_reads_each_event_once() {
    let text = counting("0.25", "");
    for (hangs, lasts) in [(3925, 150), (3950, 200), (3990, 900), (1000, 3050)] {
        let mut slow = Slow::new(&text, &|_| ms(1), 17);
        slow.hangs = vec![[ms(hangs), ms(lasts)]];
        let slow = slow.plays(&text);
        assert!(slow.stood > 0 && slow.ticks.len() >= 4, "{}", slow.record);
        slow.is_recorded();
        for tick in &slow.ticks {
            let Some(Value::List(both)) = &tick.value else {
                panic!("{tick:?}");
            };
            assert_eq!(both[0], both[1], "{hangs} {lasts}");
        }
    }
}

/// ADR-0076: two versions never come with one tick of `main`, also where both are saved while one picture lasts, for no
/// recording could say so.
#[test]
fn two_versions_saved_in_one_picture_come_one_after_the_other() {
    let [text, next, last] =
        [("60", ""), ("0.25", " 1"), ("60", " 2")].map(|(a, b)| counting(a, b));
    let mut slow = Slow::new(&text, &|_| ms(1), 17);
    slow.versions = vec![(ms(600), &last), (ms(300), &next)];
    let slow = slow.plays(&text);
    assert_eq!(slow.swaps, 2);
    slow.is_recorded();
}

/// One that is seen on a screen, then a version of it that is seen there as well, and one that is seen on another one.
const SEEN: [&str; 3] = [
    "(Venue F (Output wall :display 1))\n(output wall (generate (pixels 2 2) (fn [p] (rgb 0.0 0.0 0.0))))\n(defisland a :tick 120 :out [(n Int :init 0) (x Float :init 0.0)] (let [n (+ (prev n 0) 1)] (send n -> n) (send (random) -> x)))\n(let [n (+ (prev n 0) 1)] [(float n) (seconds now) (seconds tick-dt) (random) (float (port a n)) (port a x)])",
    "(Venue F (Output wall :display 1))\n(output wall (generate (pixels 2 2) (fn [p] (rgb 1.0 0.0 0.0))))\n(defisland a :tick 100 :out [(n Int :init 0) (x Float :init 0.0)] (let [n (+ (prev n 0) 1)] (send n -> n) (send (random) -> x)))\n(let [n (+ (prev n 0) 1)] [(float n) (seconds now) (float (port a n)) (port a x)])",
    "(Venue F (Output wall :display 1) (Output floor :display 2))\n(output floor (generate (pixels 2 2) (fn [p] (rgb 1.0 0.0 0.0))))\n(let [n (+ (prev n 0) 1)] [(float n) (seconds now)])",
];

/// LAG-21, LAG-26, LAG-28: `main` computes as many pictures as the screen shows, also where another one takes its place in
/// the middle of the show, and the recording gives the same.
#[test]
fn what_the_screen_shows_stands_in_the_recording() {
    let screens: &[&[(Duration, &str, Option<&str>)]] = &[
        &[(ms(0), "wall", Some("59.94"))],
        &[(ms(0), "wall", Some("144"))],
        &[
            (ms(0), "wall", Some("23.976")),
            (ms(900), "wall", Some("75")),
        ],
        &[
            (ms(300), "wall", Some("143.981")),
            (ms(700), "wall", None),
            (ms(1300), "wall", Some("30")),
        ],
        // With each of these another picture comes next, also where a version waits for it.
        &[
            (ms(0), "wall", Some("23.976")),
            (ms(110), "wall", Some("240")),
            (ms(200), "wall", Some("23.976")),
            (ms(710), "wall", Some("240")),
            (ms(800), "wall", Some("23.976")),
            (ms(910), "wall", Some("240")),
        ],
    ];
    let catches_up = SEEN[1].replace(":tick 100", ":tick 120 :max-catchup 0.5");
    let (mut stood, mut swaps) = (0, 0);
    for screens in screens {
        for takes in TAKES {
            for saved in [None, Some(ms(100)), Some(ms(700)), Some(ms(900))] {
                let mut slow = Slow::new(SEEN[0], takes, 2);
                slow.screens = screens;
                slow.versions = saved.iter().map(|&at| (at, SEEN[1])).collect();
                let slow = slow.plays(SEEN[0]);
                slow.is_recorded();
                assert_eq!(slow.swaps, usize::from(saved.is_some()));
                (stood, swaps) = (stood + slow.stood, swaps + slow.swaps);
                // What the first one has left out the later one would still compute (LAG-12, RAND-03).
                if saved.is_some() {
                    let mut slow = Slow::new(SEEN[0], takes, 2);
                    slow.screens = screens;
                    slow.versions = saved.iter().map(|&at| (at, &*catches_up)).collect();
                    slow.plays(SEEN[0]).is_recorded();
                }
            }
        }
    }
    assert!(stood > 1000 && swaps > 80, "{stood} {swaps}");
}

/// LAG-21, LAG-25: the pictures come one after the other as the screen shows them, not two at once and then none.
#[test]
fn the_pictures_come_as_the_screen_shows_them() {
    let at_once = |_| Duration::ZERO;
    let comes = |text: &str, screens: &[(Duration, &str, Option<&str>)], later: Option<&str>| {
        let mut slow = Slow::new(text, &at_once, 4);
        slow.screens = screens;
        slow.versions = later.iter().map(|text| (ms(2000), *text)).collect();
        slow.plays(text).given
    };
    let is_even = |given: &[Duration], period: f64| {
        assert!(given.len() > 50, "{period}: {given:?}");
        for of in given.windows(2) {
            let apart = (of[1] - of[0]).as_secs_f64() / period;
            assert!((0.99..1.01).contains(&apart), "{period}: {apart} {given:?}");
        }
    };
    let after = |given: &[Duration], from: u64, to: u64| -> Vec<Duration> {
        let is_there = |of: &&Duration| (ms(from)..ms(to)).contains(of);
        given.iter().filter(is_there).copied().collect()
    };
    for (screen, rate) in [
        ("60", 60.0),
        ("59.94", 59.94),
        ("144", 144.0),
        ("240", 240.0),
    ] {
        let given = comes(SEEN[0], &[(ms(0), "wall", Some(screen))], None);
        is_even(&after(&given, 0, 4000), 1.0 / rate);
    }
    // Without a screen there are 60, and with the next version it is another one.
    let screens = [
        (ms(1000), "wall", Some("144")),
        (ms(0), "floor", Some("30")),
    ];
    let given = comes(SEEN[0], &screens, Some(SEEN[2]));
    is_even(&after(&given, 0, 990), 1.0 / 60.0);
    is_even(&after(&given, 1050, 1990), 1.0 / 144.0);
    is_even(&after(&given, 2050, 4000), 1.0 / 30.0);
}

/// LAG-08: `main` computes only the last picture that is due, so none is later than the one before it takes and a period of
/// the display, however long that goes on.
#[test]
fn a_show_does_not_fall_back_more_and_more() {
    let text = PROGRAMS[0][0];
    for time in [17, 38, 100, 260] {
        let takes = |_| ms(time);
        let slow = Slow::new(text, &takes, 20).plays(text);
        let latest = slow.late.iter().max().unwrap();
        assert!(*latest <= 2 * ms(time) + ms(17), "{time}: {latest:?}");
        // And it shows as many as it can.
        let most = 20_000 / time;
        let given = slow.ticks.len() as u64;
        assert!(
            given <= most + 1 && most <= given + given / 5,
            "{given}: {most}"
        );
    }
}

/// LAG-31, LAG-32.
#[test]
fn play_says_which_island_does_not_keep_up() {
    let text = "(defisland a :tick 50 :out [(n Int :init 0)] (let [n (+ (prev n 0) 1)] (send n -> n)))\n(let [n (+ (prev n 0) 1)]\n  (+ n (port a n)))";
    // For six seconds it is too slow.
    let takes = |n| ms(if n < 150 { 40 } else { 1 });
    let slow = Slow::new(text, &takes, 90).plays(text);
    let of_main = |of: &&(Duration, Says)| match &of.1 {
        Says::Behind(of) => of.island == "main",
        Says::KeepsUp(of) => of == "main",
    };
    let said: Vec<_> = slow.said.iter().filter(of_main).collect();
    let [(begins, Says::Behind(behind)), (ends, Says::KeepsUp(_))] = said[..] else {
        panic!("{said:?}");
    };
    let is_about = |time: &Duration, seconds: u64| {
        time.abs_diff(Duration::from_secs(seconds)) < Duration::from_millis(1100)
    };
    assert!(
        is_about(begins, 3) && is_about(ends, 66),
        "{begins:?} {ends:?}"
    );
    assert_eq!(behind.beat, Beat::Picture);
    assert!((24..=26).contains(&behind.computes), "{behind:?}");
    assert!((59..=61).contains(&behind.of), "{behind:?}");
    assert!(behind.since_swap.is_none() && behind.has > ms(16) && behind.has < ms(17));
    let (place, _) = behind.dearest.as_ref().unwrap();
    assert!((2..=3).contains(&place.line), "{place:?}");

    // One hang after the other, but never in three seconds in a row.
    let takes = |n| ms(if n % 100 == 50 { 900 } else { 1 });
    let slow = Slow::new(text, &takes, 30).plays(text);
    assert!(slow.stood >= 9 && slow.said.is_empty(), "{:?}", slow.said);
}

/// LAG-31: after a swap it says since which one.
#[test]
fn play_says_since_which_swap_an_island_does_not_keep_up() {
    let [text, later] = PROGRAMS[0];
    let takes = |n| ms(if n < 100 { 1 } else { 40 });
    let mut slow = Slow::new(text, &takes, 8);
    slow.versions = vec![(ms(1400), text), (ms(500), later)];
    let slow = slow.plays(text);
    let [(_, Says::Behind(behind))] = &slow.said[..] else {
        panic!("{:?}", slow.said);
    };
    assert_eq!((slow.swaps, behind.since_swap), (2, Some(2)));
}

/// LAG-31: an island whose own ticks are short waits for another one, and it says for which: the one that computes longest.
#[test]
fn play_says_for_whom_an_island_waits() {
    let island = |name: &str, elements: u32| {
        format!(
            "(defisland {name} :tick 60 :out [(n Int :init 0)]\n  \
               (let [n (+ (prev n 0) 1)] (send (fold n (range {elements}) (fn [a b] (max a (mod (+ b n) 1000)))) -> n)))\n"
        )
    };
    let islands = [("a", 10), ("b", 4000), ("c", 10)];
    let islands: String = islands.map(|(name, n)| island(name, n)).concat();
    let text = format!("{islands}(+ (port a n) (port b n) (port c n))");
    let slow = Slow::new(&text, &|_| ms(40), 5).plays(&text);
    let mut waits: Vec<_> = Vec::new();
    for (_, of) in &slow.said {
        let Says::Behind(of) = of else {
            panic!("{of:?}");
        };
        let for_whom = of.waits_for.as_ref().map(|(island, _)| island.as_str());
        waits.push((of.island.as_str(), for_whom));
    }
    assert_eq!(waits, [("main", Some("b"))], "{:?}", slow.said);
}
