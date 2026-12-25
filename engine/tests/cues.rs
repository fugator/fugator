//! Cues, presets, the keys of a desk and `Panic` (`99-cues`). What a program gives is not stated here (AGENTS.md rule 30):
//! what it gives is held against another program, another recording or the same one without a line.

use std::ops::ControlFlow;

use fugator::command::{Rehearsal, in_short, rehearse};
use fugator::picture::Picture;
use fugator::play::{Change, Host, Incoming, New, Sent, begins_at, play, recorded, script_line};
use fugator::project::{File, Project};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

/// Two lists over the same Controls, with blends, an enum, an island that hears of cues, and keys.
const SHOW: &str = "\
(defenum Scene (Calm) (Storm (much Float)))
(Control w :default 0.0 :range [0 1])
(Control n :default 2 :range [0 9])
(Control scene :default (Calm))
(Trigger flash)
(defisland world :tick 120 :in [(cmd (Events Int))] :out [(all Int :init 0)]
  (let [all (+ (prev all 0) (count cmd))] (send all -> all)))
(Presets Looks
  (Preset calm {w 0.1 n 3 scene (Calm)})
  (Preset storm {w 1.0 n 8 scene (Storm 0.5)}))
(Cues Evening :update-fade 0.05
  (Cue 1 \"in\" :recall calm)
  (Cue 2 :recall storm :set {w 0.75} :fade 0.1 :do [(Send world cmd 1)] :then [(Send world cmd 2)])
  (Cue out :recall calm :fade 0.2))
(Cues Side (Cue 1 :set {n 5} :fade 0.05))
(Bindings Desk
  (Bind (key :space) (Go Evening))
  (Bind (key :s) (Go Side))
  (Bind (key :f) flash)
  (Bind (key :escape) (Panic)))
[(control w) (float (control n)) (xfade (control scene) ((Calm) 0.0) ((Storm much) much))
 (float (port world all)) (if (fired? flash) 1.0 0.0)]";

/// The keys and hands of an evening, each with its tick of `show`.
const EVENING: &[(u64, &str)] = &[
    (1, "Desk (key :space)"),
    (4, "Desk (key :space)"),
    (7, "Desk (key :f)"),
    (9, "n 9"),
    (12, "Desk (key :s)"),
    (15, "Desk (key :escape)"),
    (17, "(Go Evening :cue 2)"),
    (21, "w 0.5"),
    (22, "Desk (key :escape)"),
    (24, "(Go Evening)"),
    (31, "(Go Evening)"),
];

/// A host without a clock.
#[derive(Default)]
struct Stage<'l> {
    lines: Vec<(u64, &'l str)>,
    /// Another version, and the tick of `show` from which on it is there.
    version: Option<(u64, String)>,
    /// How many ticks of `show` there are, and the one that is computed.
    ends: u64,
    now: u64,
    /// The program and each line that was taken, as a script.
    taken: String,
    refused: Vec<String>,
    /// Where cues have moved a fader, each time with the tick of `show`.
    moved: Vec<(u64, String, Value)>,
    ticks: Vec<Tick>,
    /// What has gone out to devices.
    sent: Vec<Sent>,
}

impl Host for Stage<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        let now = self.lines.iter().filter(|(of, _)| *of == k);
        (k < self.ends).then(|| now.map(|of| Incoming::Line(of.1.to_string())).collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        match judged {
            Ok(()) => self.taken += &(script_line(k, line).unwrap() + "\n"),
            Err(_) => self.refused.push(line.to_string()),
        }
    }

    fn moves(&mut self, faders: Vec<(&str, Value)>) {
        let faders = faders.into_iter();
        let moved = faders.map(|(name, value)| (self.now, name.to_string(), value));
        self.moved.extend(moved);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn sends(&mut self, sent: Vec<Sent>) {
        self.sent.extend(sent);
    }

    fn changes(&mut self) -> Option<New> {
        let now = self.now;
        let (_, text) = self.version.as_ref().filter(|of| of.0 <= now)?;
        Some(New {
            text: text.clone(),
            confirm: false,
        })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        assert!(matches!(change, Change::Swapped { .. }), "{change:?}");
        self.version = None;
    }
}

/// Plays a program for so many ticks of `main`.
fn played<'l>(
    text: &str,
    lines: &[(u64, &'l str)],
    version: Option<(u64, String)>,
    ticks: usize,
) -> Stage<'l> {
    let mut stage = Stage {
        lines: lines.to_vec(),
        version,
        ends: 2 * ticks as u64,
        taken: recorded(text).unwrap(),
        ..Stage::default()
    };
    let outcome = play(&Program::new(text), None, &mut stage);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    stage
}

/// A program with these lines, each behind its tick.
fn with(text: &str, lines: &[(u64, &str)]) -> String {
    let lines = lines.iter().map(|&(k, line)| script_line(k, line).unwrap());
    text.to_string() + "\n" + &lines.collect::<Vec<_>>().join("\n")
}

fn rehearsed(text: &str, ticks: usize) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::of_block(text, ticks)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn values(ticks: &[Tick]) -> Vec<&Option<Value>> {
    ticks.iter().map(|of| &of.value).collect()
}

/// A program with one Control `w` and these cues.
fn of_one(cues: &str) -> String {
    format!("(Control w :default 0.25 :range [0 1])\n{cues}\n(control w)")
}

/// What was pressed and moved is a script that computes the evening again (ZS-10).
#[test]
fn an_evening_is_computed_again() {
    let stage = played(SHOW, EVENING, None, 24);
    assert_eq!(stage.refused, [""; 0]);
    assert_eq!(stage.ticks, rehearsed(&stage.taken, 24));
    let dark: Vec<bool> = stage.ticks.iter().map(|of| of.is_dark).collect();
    let is_on = |k: usize| (8..11).contains(&k);
    assert_eq!(dark, (0..24).map(is_on).collect::<Vec<_>>());
}

/// Another version that says the same of each cue changes nothing, wherever a blend is (CUE-51, CUE-03), and what one
/// changes at a cue is over with the next that sets the same (CUE-52, CUE-20).
#[test]
fn a_version_goes_on_with_the_evening() {
    let of = |version| played(SHOW, EVENING, version, 40).ticks;
    let without = of(None);
    let same = SHOW.replace("\"in\"", "\"the audience comes in\"");
    let same = same.replace(":fade 0.2)", ":fade 0.2)\n  (Cue end :set {w 0.0})");
    let other = SHOW.replace(":set {w 0.75}", ":set {w 0.6 n 1}");
    for k in (3..30).step_by(4) {
        // Only the last `Go` finds the cue that has come, so it is left out.
        let last = EVENING.len() - 1;
        let stage = played(SHOW, &EVENING[..last], Some((k, same.clone())), 40);
        assert_eq!(stage.ticks, without, "a swap at {k}");
        let changed = of(Some((k, other.clone())));
        assert_eq!(changed.last(), without.last(), "a swap at {k}");
        // From the tick before the last cue on, it comes too late.
        assert_eq!(changed == without, k >= 23, "a swap at {k}");
    }
}

/// A `Go` without a blend does what a hand does (CUE-23, CUE-25), and a key does what stands behind it (CUE-41).
#[test]
fn a_cue_is_a_hand_at_the_faders() {
    let text = of_one(
        "(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :set {w 1.0} :fade 0.1))
(Bindings Desk (Bind (key :g) (Go M)))",
    );
    let of = |lines: &[(u64, &str)]| rehearsed(&with(&text, lines), 12);
    assert_eq!(of(&[(3, "(Go M)")]), of(&[(3, "w 0.5")]));
    let twice = of(&[(3, "(Go M)"), (6, "(Go M)")]);
    let keys = of(&[(3, "Desk (key :g)"), (6, "Desk (key :g)")]);
    assert_eq!(twice, keys);
    assert_eq!(twice, of(&[(3, "(Go M)"), (6, "(Go M :cue 2)")]));
    // A hand ends the blend (CUE-32), and the last cue is the last (CUE-17).
    let ended = of(&[(3, "(Go M)"), (6, "(Go M)"), (10, "w 0.5")]);
    let by_hand = of(&[(3, "w 0.5")]);
    assert_ne!(ended, by_hand);
    assert_eq!(ended[6..], by_hand[6..]);
    assert_eq!(twice, of(&[(3, "(Go M)"), (6, "(Go M)"), (20, "(Go M)")]));
}

/// What the program does not have does nothing, and the reason comes back.
#[test]
fn what_nobody_has_bound_is_refused() {
    let lines = [
        (2, "Desk (key :x)"),
        (2, "Desk"),
        (3, "Desc (key :space)"),
        (3, "(Go Morning)"),
        (4, "(Go Evening :cue 7)"),
        (4, "(Go"),
        (5, "(Panic 1)"),
    ];
    let stage = played(SHOW, &lines, None, 6);
    assert_eq!(stage.refused, lines.map(|of| of.1));
    let alone = played(SHOW, &[], None, 6);
    assert_eq!(stage.ticks, alone.ticks);
}

/// An entry that is not written as its chapter says is no abort, whatever is missing in it.
#[test]
fn an_entry_that_is_written_otherwise_stops_the_engine() {
    let entries = [
        "(Cues M (Cue))",
        "(Cues M (Cue) (Cue 1))",
        "(Cues M (Cue 1 :fade))",
        "(Cues M () 1 (Cue 1 :do (Go M)))",
        "(Presets P (Preset) (Preset a) (Preset a {w}))",
        "(Bindings B (Bind) (Bind (key)) (Bind (key :a)) (Bind (midi-cc 128) w))",
        "(Cues)",
    ];
    for entry in entries {
        let text = of_one(entry);
        let outcome = run(&Program::new(&text), &Recording::ticks(1));
        assert!(
            !matches!(outcome, Outcome::Values { .. }),
            "{entry}: {outcome:?}"
        );
    }
}

/// A desk that shows where cues move its faders shows what the program reads of them (CUE-24).
#[test]
fn a_desk_sees_where_the_faders_stand() {
    let text = of_one("(Cues M (Cue 1 :set {w 1.0} :fade 0.1))");
    let stage = played(&text, &[(4, "(Go M)"), (10, "w 0.0")], None, 12);
    // `main` reads in a tick what `show` sent in the one before it (PORT-27).
    let read = stage.moved.iter().filter(|(k, ..)| k % 2 == 1);
    let mut stood = Vec::new();
    for (k, name, value) in read {
        let tick = &stage.ticks[(*k as usize).div_ceil(2)];
        assert_eq!((name.as_str(), Some(value)), ("w", tick.value.as_ref()));
        stood.push(value);
    }
    assert!(stood.len() > 1 && stood[0] != stood[1]);
    // The hand ends it, and what it does the desk knows by itself.
    assert!(stage.moved.iter().all(|&(k, ..)| (4..=10).contains(&k)));
}

/// Under `Panic` every picture is black (CUE-49), the program goes on (CUE-50), and a second one ends it (CUE-48).
#[test]
fn panic_makes_the_picture_black_and_nothing_else() {
    let text = "\
(Control w :default 0.25 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade 0.1))
(let [n (+ (prev n 0) 1)] (generate (rel 1.0) (fn [p] (+ (control w) (float n)))))";
    let lines = [(4, "(Panic)"), (5, "w 0.5"), (6, "(Go M)"), (10, "(Panic)")];
    let given = |lines: &[(u64, &str)]| {
        let text = with(text, lines);
        let file = File {
            name: "a.fuga".to_string(),
            text,
        };
        let project = Project::new(file, Vec::new()).unwrap();
        let rehearsal = Rehearsal {
            size: Size::Of(3, 2),
            ticks: 8,
            limit: None,
        };
        let mut pictures = Vec::new();
        let mut keep = |_, picture: Picture| {
            pictures.push(picture);
            Ok(None)
        };
        let answer = rehearse(&project, rehearsal, None, in_short, Some(&mut keep)).unwrap();
        assert!(answer.is_whole() && pictures.len() == 8);
        (answer.ticks, pictures)
    };
    let (dark, black) = given(&lines);
    let (bright, seen) = given(&lines[1..3]);
    for (k, (with, without)) in dark.iter().zip(&bright).enumerate() {
        assert_eq!(with.value, without.value, "tick {k}");
        assert_eq!(with.is_dark, (2..5).contains(&k), "tick {k}");
        let expected = match with.is_dark {
            true => seen[k].black(),
            false => seen[k].clone(),
        };
        assert_eq!(black[k], expected, "tick {k}");
        assert_eq!(seen[k].black().size(), seen[k].size());
        assert_ne!(seen[k].black().rgba(), seen[k].rgba());
    }
}

/// `Panic` lets every fader stand where it stands (CUE-46), and what waits behind a cue does not come any more
/// (CUE-47).
#[test]
fn panic_stops_what_is_on_its_way() {
    let until = [(1, "(Go Evening)"), (3, "(Go Evening)"), (9, "(Panic)")];
    let ticks = rehearsed(&with(SHOW, &until), 40);
    assert_ne!(ticks[3].value, ticks[4].value, "nothing was on its way");
    let stands = &values(&ticks)[5..];
    assert!(stands.iter().all(|of| of == &stands[0]), "{stands:?}");
    let goes_on = rehearsed(&with(SHOW, &until[..2]), 40);
    assert_ne!(goes_on[39].value, ticks[39].value);
}

/// What a cue sends to a device goes out in the tick of the `Go` or behind its blend (CUE-33 to CUE-35), and is what the
/// program itself would send.
#[test]
fn a_cue_sends_to_a_device() {
    let text = "\
(OscOut hall :address \"127.0.0.1\" :port 9000)
(Trigger flash)
(Cues M (Cue 1 :fade 0.05 :do [(Send hall (osc \"/light\" 0.5 1))] :then [(Send hall (osc \"/dark\"))]))
(when (fired? flash) (send (osc \"/light\" 0.5 1) -> hall))
(when (fired? flash) (send (osc \"/dark\") -> hall))";
    let sent = |line: &str| {
        let stage = played(text, &[(3, line)], None, 8);
        assert_eq!(stage.refused, [""; 0]);
        stage.sent
    };
    let (by_a_cue, by_main) = (sent("(Go M)"), sent("flash"));
    let what = |sent: &[Sent]| -> Vec<(String, Value)> {
        let what = sent
            .iter()
            .map(|of| (of.device.clone(), of.message.clone()));
        what.collect()
    };
    assert_eq!(what(&by_a_cue), what(&by_main));
    let when: Vec<_> = by_a_cue.iter().map(|of| of.at).collect();
    assert_eq!(when, [begins_at(3), begins_at(9)]);
}
