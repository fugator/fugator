//! Cues, presets, the keys of a desk and `Panic` (`99-cues`). What a program gives is not stated here (AGENTS.md rule 30):
//! what it gives is held against another program, another recording or the same one without a line.

use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use fugator::command::{Performance, Rehearsal, Taken, Told, in_short, perform, rehearse};
use fugator::media::{Does, Played, SECOND};
use fugator::medium::{Inside, Medium};
use fugator::picture::Picture;
use fugator::play::{
    Change, Host, Incoming, New, OnCue, Peripheral, Seen, Sent, begins_at, play, recorded,
    script_line,
};
use fugator::project::{File, Project};
use fugator::shown::shown_value;
use fugator::{Finding, Outcome, Place, Program, Recording, Size, Tick, Value, run};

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

/// What stands in a file in which nobody looks.
#[derive(Debug)]
struct Nothing;

impl Inside for Nothing {}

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
    /// What a desk is told of its faders, by lines and by cues, in this order.
    desk: Vec<String>,
    ticks: Vec<Tick>,
    /// How the lists of cues stand behind each tick.
    cues: Vec<Vec<OnCue>>,
    /// What has gone out to devices.
    sent: Vec<Sent>,
    /// The sources whose files are to be read.
    loads: Vec<String>,
    /// What the outputs for sound get, each by its name.
    sounds: Vec<(String, Played)>,
    /// In which tick of `show` each other version came, or why it did not.
    changed: Vec<(u64, Result<(), String>)>,
    /// What gave a cue, a control of the desk or a `Send` nothing it could use, each with its line.
    dropped: Vec<(String, u32)>,
}

impl Host for Stage<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    /// Each source is a sound of a minute.
    fn loads(&mut self, sources: &[Peripheral]) {
        self.loads = sources.iter().map(|of| of.name.clone()).collect();
    }

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        let sound = |name| {
            let medium = Medium::sound((60 * SECOND) as i64, Arc::new(Nothing));
            Incoming::Medium(name, Some(medium))
        };
        Some(self.loads.drain(..).map(sound).collect())
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        let now = self.lines.iter().filter(|(of, _)| *of == k);
        (k < self.ends).then(|| now.map(|of| Incoming::Line(of.1.to_string())).collect())
    }

    fn judged(&mut self, k: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        match judged {
            Ok(()) => {
                self.taken += &(script_line(k, line).unwrap() + "\n");
                self.desk.push(line.to_string());
            }
            Err(_) => self.refused.push(line.to_string()),
        }
    }

    fn moves(&mut self, faders: Vec<(&str, Value)>) {
        for (name, value) in faders {
            self.desk.push(format!("{name} {}", shown_value(&value)));
            self.moved.push((self.now, name.to_string(), value));
        }
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn looks(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.cues.push(seen.cues);
    }

    fn sends(&mut self, sent: Vec<Sent>) {
        self.sent.extend(sent);
    }

    fn drops(&mut self, expressions: Vec<Place>) {
        let told = expressions.into_iter();
        self.dropped
            .extend(told.map(|of| (of.word.unwrap_or_default(), of.line)));
    }

    fn sounds(&mut self, output: &str, tick: Played) {
        self.sounds.push((output.to_string(), tick));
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
        let judged = match change {
            Change::Swapped { .. } => Ok(()),
            other => Err(format!("{other:?}")),
        };
        self.changed.push((self.now, judged));
        self.version = None;
    }
}

/// So many units of show time.
fn lasts(units: i128) -> Duration {
    Duration::from_nanos((units * 1_000_000_000 / SECOND) as u64)
}

/// Plays a program for so many ticks of `main`; its other version comes.
fn played<'l>(
    text: &str,
    lines: &[(u64, &'l str)],
    version: Option<(u64, String)>,
    ticks: usize,
) -> Stage<'l> {
    let comes = version.is_some();
    let stage = tried(text, lines, version, ticks);
    let has_come = stage.changed.iter().map(|of| of.1.clone());
    assert_eq!(has_come.collect::<Vec<_>>(), vec![Ok(()); comes.into()]);
    stage
}

/// The same, and its other version may stay out.
fn tried<'l>(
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

/// What a cue gives a Control is found to lie outside its `:range` as under its `:default` (CUE-11, SRC-12), and gives
/// what it gives there, also where it computes with signs, operators and interfaces of the program, wherever they stand.
#[test]
fn a_cue_computes_with_what_the_program_defines() {
    let mut definitions = [
        "(defrecord L (x Float))",
        "(defop spare [(a L) (b L)] -> L (L :x (+ a.x b.x)))",
        "(defop * [(a L) (b L)] -> L (L :x (+ a.x b.x)))",
        "(defop + [(a L) (b L)] -> L (L :x (* a.x b.x)))",
        "(defop half [(a L)] -> Float (let [b (+ a (L :x 0.5))] b.x))",
        "(instance Lerp L (lerp [a b w] (* a b)))",
        "(instance Lerp Bool (lerp [a b w] (if (< w 0.5) a b)))",
    ];
    let values = [
        "(let [g (* (L :x 0.25) (L :x 0.5))] g.x)",
        "(let [g (* (L :x 1.0) (L :x 0.5))] g.x)",
        "(let [g (+ (L :x 1.0) (L :x 0.5))] g.x)",
        "(let [g (+ (L :x 2.0) (L :x 2.0))] g.x)",
        "(half (L :x 1.5))",
        "(half (L :x 2.5))",
        "(let [g (lerp (L :x 0.5) (L :x 0.25) 0.5)] g.x)",
        "(let [g (lerp (L :x 1.0) (L :x 1.0) 0.5)] g.x)",
        "(if (lerp true false 0.25) 0.5 5.0)",
        "(if (lerp true false 0.25) 5.0 0.5)",
    ];
    let of = |text: &str| match run(&Program::new(text), &Recording::of_block(text, 6)) {
        Outcome::Values { mut ticks, .. } => Ok(ticks.pop().unwrap().value),
        Outcome::Error { findings } => Err(findings.into_iter().map(|of| of.code).collect()),
        other => panic!("{text}: {other:?}"),
    };
    let mut outcomes: Vec<Result<Option<Value>, Vec<String>>> = Vec::new();
    for _ in 0..definitions.len() {
        definitions.rotate_left(1);
        for value in values {
            let program = |default: &str, set: &str, order: bool| {
                let desk = format!(
                    "(Control w :default {default} :range [0 1])\n(Cues M (Cue 1 :set {{w {set}}}))"
                );
                let definitions = definitions.join("\n");
                let forms = match order {
                    true => [&desk, &definitions],
                    false => [&definitions, &desk],
                };
                format!("{}\n{}\n(control w)", forms[0], forms[1])
            };
            for order in [false, true] {
                let by_a_cue = of(&with(&program("0.0", value, order), &[(2, "(Go M)")]));
                assert_eq!(by_a_cue, of(&program(value, "0.0", order)), "{value}");
                outcomes.push(by_a_cue);
            }
        }
    }
    // Wherever they stand, each value gives the same, and some of them lie outside.
    let first = &outcomes[..2 * values.len()];
    assert!(outcomes.chunks(first.len()).all(|of| of == first));
    assert!(first.iter().any(Result::is_ok) && first.iter().any(Result::is_err));
}

/// What is wrong in an instance takes no finding from a value that does not need it (FIND-02, CUE-11).
#[test]
fn a_broken_instance_hides_nothing_elsewhere() {
    let found = |instance: &str, value: &str| {
        let cues = format!("(Cues M (Cue 1 :set {{w {value}}}))");
        let text = format!("(defrecord L (x Float))\n{instance}\n{}", of_one(&cues));
        match run(&Program::new(&text), &Recording::ticks(1)) {
            Outcome::Error { findings } => findings,
            other => panic!("{text}: {other:?}"),
        }
    };
    let broken = "(instance Lerp L (lerp [a b w] (L :x (+ true a.x))))";
    let alone = found(broken, "0.5");
    for value in ["(lerp 5.0 7.0 0.5)", "(let [g (L :x 5.0)] g.x)"] {
        let without = found(&broken.replace("true", "1.0"), value);
        let both = [&alone[..], &without].concat();
        assert_eq!(found(broken, value), both, "{value}");
    }
}

/// A desk that shows where cues move its faders shows what the program reads of them (CUE-24).
#[test]
fn a_desk_sees_where_the_faders_stand() {
    let text = of_one("(Cues M (Cue 1 :set {w 1.0} :fade 0.1))");
    let stage = played(&text, &[(4, "(Go M)")], None, 12);
    assert!(stage.moved.len() > 3 && stage.moved[0].2 != stage.moved[1].2);
    for (k, name, value) in &stage.moved {
        // A hand that lets it stand there is the same to `main`, which reads in a tick what `show` sent in the one
        // before it (PORT-27).
        let line = format!("w {}", shown_value(value));
        let by_hand = rehearsed(&with(&text, &[(*k, &line)]), 12);
        let there = by_hand[*k as usize / 2 + 1].value.as_ref();
        assert_eq!((name.as_str(), Some(value)), ("w", there));
    }
    let last = stage.moved.last().map(|of| &of.2);
    assert_eq!(last, stage.ticks[11].value.as_ref());
}

/// What a desk is told last of a fader is where it stands, whenever a hand comes in between (CUE-23, CUE-32), also that
/// of a control that turns and does not say where to (CUE-40).
#[test]
fn a_desk_does_not_put_a_fader_back() {
    let text = of_one(
        "(Cues M (Cue 1 :set {w 1.0} :fade 0.1) (Cue 2 :set {w 0.5}))
(Bindings Desk (Bind (midi-cc 1) w))",
    );
    for k in 4..20 {
        for lines in [
            &[(4, "(Go M)"), (k, "w 0.125")][..],
            &[(4, "(Go M)"), (k, "Desk (midi-cc 1) 0.125")],
            &[(k, "w 0.125"), (k, "Desk (midi-cc 1) 0.75")],
            &[(k, "Desk (midi-cc 1) 0.75"), (k, "w 0.125")],
            &[(4, "(Go M)"), (k, "w 0.125"), (k + 1, "(Go M)")],
            &[(4, "(Go M)"), (k, "(Go M)"), (k, "w 0.125")],
            &[(4, "(Go M)"), (k, "w 0.125"), (k, "(Go M)")],
        ] {
            let stage = played(&text, lines, None, 14);
            let told = stage.desk.iter().rev().find(|of| of.starts_with("w "));
            let stands = stage.ticks[13].value.as_ref().map(shown_value);
            assert_eq!(told.map(|of| &of[2..]), stands.as_deref(), "{lines:?}");
        }
    }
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
        let mut keep = |_, picture: Taken| {
            pictures.push(picture.seen());
            Ok(None)
        };
        let answer = rehearse(&project, rehearsal, None, in_short, Some(&mut keep)).unwrap();
        assert!(answer.is_whole() && pictures.len() == 8);
        (answer.ticks, pictures)
    };
    let is_black = |of: &Picture| of.light().iter().flatten().all(|light| *light == 0.0);
    let (dark, black) = given(&lines);
    let (bright, seen) = given(&lines[1..3]);
    for (k, (with, without)) in dark.iter().zip(&bright).enumerate() {
        assert_eq!(with.value, without.value, "tick {k}");
        assert_eq!(with.is_dark, (2..5).contains(&k), "tick {k}");
        match with.is_dark {
            true => assert!(is_black(&black[k]), "tick {k}"),
            false => assert_eq!(black[k], seen[k], "tick {k}"),
        }
        assert_eq!(black[k].size(), seen[k].size());
        assert!(!is_black(&seen[k]));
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

/// From the tick of a `Panic` on every output for sound is silent, also in the middle of a tick of a slow island, and
/// from the next one on it is heard again (CUE-49); meanwhile each voice goes on (CUE-50).
#[test]
fn panic_is_silent_at_once() {
    let text = "\
(Sound a :file \"a.wav\")
(AudioOut near :device \"near\")
(AudioOut far :device \"far\")
(defisland slow :tick 4 (output far (* 0.5 (audio a))))
(output near (audio a))";
    let panics = [21, 25, 47, 48, 71, 72, 75, 95];
    let lines = panics.map(|k| (k, "(Panic)"));
    let (dark, bright) = (
        played(text, &lines, None, 60).sounds,
        played(text, &[], None, 60).sounds,
    );
    // What an output plays at this time, and how long ago that began.
    let at = |sounds: &[(String, Played)], output: &str, now: Duration| {
        let of = sounds.iter().filter(|of| of.0 == output);
        let mut begun = of.filter(|of| lasts(of.1.at) <= now);
        let of = &begun.next_back().unwrap().1;
        assert!(now < lasts(of.at + of.lasts), "{output}");
        let [voice] = &of.voices[..] else {
            panic!("one voice")
        };
        let since = (now - lasts(of.at)).as_secs_f64();
        let place = lasts(voice.place).as_secs_f64() + since;
        (voice.voice, voice.does, place, voice.factor)
    };
    for output in ["near", "far"] {
        // In its first tick a voice waits (FILE-10).
        for k in 31..119 {
            let now = begins_at(k) + Duration::from_micros(1);
            let [with, without] = [&dark, &bright].map(|of| at(of, output, now));
            let is_dark = panics.iter().filter(|&&of| of <= k).count() % 2 == 1;
            assert_eq!(with.3 == [0.0; 2], is_dark, "{output} at {k}");
            assert!(with.3 == without.3 || is_dark, "{output} at {k}");
            assert_eq!(with.0, without.0, "{output} at {k}");
            // What has gone to its place in a tick plays on from there in the rest of it.
            assert!(with.1 == without.1 || with.1 == Does::Plays);
            assert_ne!(without.1, Does::Waits);
            assert!((with.2 - without.2).abs() < 1e-6, "{output} at {k}");
        }
    }
}

/// A Control keeps its type over a swap: a version that gives it another one, or changes what stands in it, does not
/// come, wherever a cue has taken it to, and the one before plays on as if there were none (SWAP-01, CUE-51).
#[test]
fn a_control_keeps_its_type() {
    let scenes = "\
(defenum Scene (Calm) (Storm Float))
(Control w :default (Storm 0.5))
(Cues M (Cue 1 :set {w (Calm)} :fade 0.2))
(xfade (control w) ((Calm) 0.0) ((Storm m) m))";
    let place = "\
(defrecord At (x Float))
(derive Lerp At)
(Control w :default (At :x 0.0))
(Cues M (Cue 1 :set {w (At :x 1.0)} :fade 0.2))
(let [at (control w)] at.x)";
    let number = of_one("(Cues M (Cue 1 :set {w 1.0} :fade 0.2))");
    let versions = [
        (
            scenes,
            scenes
                .replace("(Storm Float)", "(Storm Float Float)")
                .replace("(Storm 0.5)", "(Storm 0.5 1.0)")
                .replace("(Storm m)", "(Storm m n)"),
        ),
        (
            scenes,
            scenes
                .replace("(Storm Float)", "(Storm Int)")
                .replace("(Storm 0.5)", "(Storm 5)")
                .replace("(Storm m) m", "(Storm m) (float m)"),
        ),
        (scenes, scenes.replace("Storm", "Wind")),
        (
            scenes,
            scenes
                .replace("(Calm) (Storm Float)", "(Calm) (Storm Float) (Dusk)")
                .replace("m))", "m) ((Dusk) 0.0))"),
        ),
        (
            place,
            place
                .replace("(x Float)", "(x Float) (y Float)")
                .replace("0.0)", "0.0 :y 0.0)")
                .replace("1.0)", "1.0 :y 1.0)"),
        ),
        (
            &number,
            number.replace("0.25 :range [0 1]", "0").replace("1.0", "1"),
        ),
    ];
    for (text, other) in versions {
        let without = played(text, &[(3, "(Go M)")], None, 24).ticks;
        for k in (2..40).step_by(5) {
            let stage = tried(text, &[(3, "(Go M)")], Some((k, other.clone())), 24);
            assert!(matches!(stage.changed[..], [(_, Err(_))]), "{other} at {k}");
            assert_eq!(stage.ticks, without, "{other} at {k}");
        }
    }
}

/// A trigger has no type that could be another one, so a program goes on with one in place of a Control, and what the
/// Control had is no press of it (SRC-19, SWAP-01). What an input of an island has been sent keeps the type of its port.
#[test]
fn what_comes_in_another_place_is_not_mistaken() {
    let control = of_one("(Cues M (Cue 1 :set {w 0.5} :fade 0.2))");
    let trigger = "(Trigger w)\n(if (fired? w) 1.0 0.0)";
    let nobody = rehearsed(trigger, 24).pop().unwrap().value;
    let pressed = rehearsed(&with(trigger, &[(3, "w")]), 24);
    let pressed = pressed.into_iter().find(|of| of.value != nobody);
    let pressed = pressed.unwrap().value;
    let hears = |takes: &str, all: &str| {
        format!(
            "\
(defisland a :tick 60 :in [(x {takes})] :out [(o Int :init 0)] (send {all} -> o))
(port a o)"
        )
    };
    let number = hears("Int :init 1", "x");
    let events = hears("(Events Int)", "(count x)");
    for k in (6..40).step_by(3) {
        for lines in [&[(3, "(Go M)")][..], &[(3, "w 0.5")], &[(k - 1, "w 0.5")]] {
            let version = Some((k, trigger.to_string()));
            let ticks = played(&control, lines, version, 24).ticks;
            assert_eq!(ticks[23].value, nobody, "{lines:?} at {k}");
            assert!(!values(&ticks).contains(&&pressed), "{lines:?} at {k}");
        }
        for (text, other) in [(&number, &events), (&events, &number)] {
            let lines = [(3, "a x 5")];
            let stage = tried(text, &lines, Some((k, other.clone())), 24);
            assert_eq!(stage.refused, [""; 0]);
            assert!(matches!(stage.changed[..], [(_, Err(_))]), "{other} at {k}");
            assert_eq!(stage.ticks, played(text, &lines, None, 24).ticks);
            played(text, &[], Some((k, other.clone())), 24);
        }
    }
}

/// Two Controls, some lists and what `main` reads of both.
fn of_two(lists: &str) -> String {
    let controls = "(Control w :default 0.25 :range [0 1])\n(Control v :default 0.0)";
    format!("{controls}\n{lists}\n[(control w) (control v)]")
}

/// What a program with these lists gives over a swap to one with others, and in which tick of `show` that came.
fn over_a_swap(
    [before, after]: [&str; 2],
    lines: &[(u64, &'static str)],
    version: u64,
) -> (Vec<Tick>, u64) {
    let other = Some((version, of_two(after)));
    let stage = played(&of_two(before), lines, other, 50);
    assert_eq!(stage.refused, [""; 0]);
    (stage.ticks, stage.changed[0].0)
}

/// What a swap changes at the active cue moves the faders as a `Go` to a cue does that says so, in the time behind
/// `:update-fade`, or else in half a second (CUE-52, CUE-53): a value that is another one, one that comes from a cue
/// before it, and one that is gone, whose Control goes to its `:default` (CUE-22).
#[test]
fn what_a_version_changes_at_the_active_cue_is_a_go() {
    let cues = "(Cue 1 :set {v 1.0}) (Cue 2 :set {w 0.5})";
    let cases = [
        ("(Cue 1 :set {v 1.0}) (Cue 2 :set {w 1.0})", "w 1.0"),
        ("(Cue 1 :set {v 2.0}) (Cue 2 :set {w 0.5})", "v 2.0"),
        ("(Cue 1 :set {v 1.0}) (Cue 2)", "w 0.25"),
    ];
    let before = format!("(Cues M {cues})");
    for (after, set) in cases {
        for (update, fade) in [(":update-fade 0.1", 0.1), ("", 0.5)] {
            let after = format!("(Cues M {update} {after})");
            let lines = [(1, "(Go M :cue 2)")];
            let (ticks, k) = over_a_swap([&before, &after], &lines, 6);
            let by_a_go = format!("(Cues M {cues} (Cue 3 :set {{{set}}} :fade {fade:?}))");
            let lines = [lines[0], (k, "(Go M :cue 3)")];
            let by_a_go = rehearsed(&with(&of_two(&by_a_go), &lines), 50);
            assert_eq!(ticks, by_a_go, "{set} in {fade}");
            assert_ne!(ticks[49].value, ticks[3].value);
        }
    }
}

/// Where the active cue is gone, nothing moves (CUE-54), and the next one is the first that came after it and is still
/// there (CUE-55). A list that has come has no active cue (CUE-57).
#[test]
fn a_list_goes_on_where_its_active_cue_is_gone() {
    let of = |n: u8| format!("(Cue {n} :set {{w 0.{n} v {n}.0}} :fade 0.1)");
    let list = |cues: &[u8]| {
        let cues: Vec<String> = cues.iter().map(|&n| of(n)).collect();
        format!("(Cues M {})", cues.join(" "))
    };
    let before = list(&[1, 2, 3, 4, 5]);
    let alone = |lines: &[(u64, &str)]| rehearsed(&with(&of_two(&before), lines), 50);
    let go = [(1, "(Go M :cue 2)"), (40, "(Go M)")];
    for (after, next) in [
        (list(&[1, 3, 4, 5]), "(Go M :cue 3)"),
        (list(&[1, 4, 5]), "(Go M :cue 4)"),
        (list(&[5, 1, 4]), "(Go M :cue 4)"),
    ] {
        // Also where it is still on its way to it.
        for version in [5, 30] {
            let (ticks, _) = over_a_swap([&before, &after], &go, version);
            assert_eq!(ticks, alone(&[go[0], (40, next)]), "{after} at {version}");
        }
    }
    let other = before.replace("Cues M", "Cues N");
    for (go, next) in [
        ("(Go M)", "(Go M :cue 1)"),
        ("(Go M :cue 3)", "(Go M :cue 3)"),
    ] {
        let (ticks, _) = over_a_swap([&other, &before], &[(1, "(Go N)"), (40, go)], 20);
        let both = format!("{other}\n{before}");
        let lines = [(1, "(Go N)"), (40, next)];
        assert_eq!(ticks, rehearsed(&with(&of_two(&both), &lines), 50), "{go}");
    }
}

/// Behind each tick a list says which cue the next `Go` makes active: a `Go` to that one does the same, and where it
/// says none, a `Go` does nothing (CUE-14, CUE-15, CUE-17), also where a version has taken cues away (CUE-55) or brought
/// the list (CUE-57).
#[test]
fn a_list_says_what_the_next_go_does() {
    let of = |n: u8| format!("(Cue {n} :set {{w 0.{n} v {n}.0}} :fade 0.1)");
    let list = |cues: &[u8]| {
        let cues: Vec<String> = cues.iter().map(|&n| of(n)).collect();
        of_two(&format!("(Cues M {})", cues.join(" ")))
    };
    let before = list(&[1, 2, 3, 4]);
    let names: Vec<String> = (0..5).map(|n| format!("(Go M :cue {n})")).collect();
    let (mut some, mut none) = (0, 0);
    for at in [None, Some(1), Some(2), Some(4)] {
        for after in [None, Some(&[1, 3, 4][..]), Some(&[4, 1]), Some(&[1])] {
            let first = at.map(|n: usize| (1, names[n].as_str()));
            let first: Vec<(u64, &str)> = first.into_iter().collect();
            let version = || after.map(|cues| (10, list(cues)));
            // What it gives and says behind each tick, with this line far behind the swap.
            let with = |line: Option<&str>| {
                let lines = first.iter().copied().chain(line.map(|line| (60, line)));
                let lines: Vec<(u64, &str)> = lines.collect();
                let stage = played(&before, &lines, version(), 50);
                (stage.ticks, stage.cues)
            };
            let still = with(None);
            let [says] = &still.1[29][..] else {
                panic!("{:?}", still.1[29]);
            };
            let active = at.map(|n| n.to_string());
            assert_eq!((says.list.as_str(), &says.cue), ("M", &active));
            let go = with(Some("(Go M)"));
            match &says.next {
                Some(next) => {
                    let named = format!("(Go M :cue {next})");
                    assert_eq!(go.0, with(Some(&named)).0, "{at:?} {after:?}");
                    assert_ne!(go.0, still.0, "{at:?} {after:?}");
                    assert_eq!(go.1[49][0].cue.as_ref(), Some(next));
                    some += 1;
                }
                None => {
                    assert_eq!(go.0, still.0, "{at:?} {after:?}");
                    assert_eq!(go.1[49][0].cue, active);
                    none += 1;
                }
            }
        }
    }
    assert!(some > 0 && none > 0);
}

/// A list says how far the time of its cue is over for as long as that moves a fader (CUE-24), also over a swap (CUE-51),
/// and until `Panic` (CUE-46). Without a `:fade` nothing is on its way (CUE-25).
#[test]
fn a_list_says_how_far_a_cue_has_come() {
    let text = of_one("(Cues M (Cue 1 :set {w 1.0} :fade 0.2) (Cue 2 :set {w 0.5}))");
    let ways = |stage: &Stage<'_>| -> Vec<Option<[f32; 2]>> {
        stage.cues.iter().map(|of| of[0].on_its_way).collect()
    };
    for version in [None, Some((10, format!("{text} ")))] {
        let stage = played(&text, &[(4, "(Go M)")], version, 24);
        let ways = ways(&stage);
        let (first, last) = stage.moved.first().zip(stage.moved.last()).unwrap();
        for (k, way) in ways.iter().enumerate() {
            let now = 2 * k as u64;
            // The tick in which it is there is the last one that moves it.
            assert_eq!(
                way.is_some(),
                (first.0..last.0).contains(&now),
                "{now} {way:?}"
            );
            if let Some([is_over, lasts]) = way {
                assert!(*lasts == 0.2 && (0.0..0.2).contains(is_over));
            }
        }
        let over: Vec<f32> = ways.iter().flatten().map(|of| of[0]).collect();
        assert!(
            over.len() > 3 && over.is_sorted_by(|a, b| a < b),
            "{over:?}"
        );
    }
    let stopped = played(&text, &[(4, "(Go M)"), (10, "(Panic)")], None, 24);
    let ways_of_it = ways(&stopped);
    assert!(ways_of_it[3].is_some() && ways_of_it[6..].iter().all(Option::is_none));
    let at_once = played(&text, &[(4, "(Go M :cue 2)")], None, 24);
    assert!(ways(&at_once).iter().all(Option::is_none));
}

/// What waits behind a cue comes over a swap where it still stands there, and what has come there waits for the next
/// `Go` (CUE-56), also what was gone in between.
#[test]
fn what_waits_behind_a_cue_must_still_stand_there() {
    let text = |sends: &[u8]| {
        let sends: Vec<String> = sends
            .iter()
            .map(|n| format!("(Send world cmd {n})"))
            .collect();
        format!(
            "\
(defisland world :tick 120 :in [(cmd (Events Int))] :out [(all Int :init 0)]
  (let [all (fold (prev all 0) cmd (fn [all n] (+ (* all 10) n)))] (send all -> all)))
(Cues M (Cue 1 :fade 0.2 :then [{}]))
(port world all)",
            sends.join(" ")
        )
    };
    let lines = [(1, "(Go M)")];
    let without = |sends: &[u8]| played(&text(sends), &lines, None, 24).ticks;
    let whole = without(&[1, 2, 3]);
    for (after, left) in [
        (&[1, 2, 3][..], &[1, 2, 3][..]),
        (&[1, 3], &[1, 3]),
        (&[4, 3, 2, 2], &[3, 2]),
        (&[4], &[]),
    ] {
        let over = |version| {
            let version = Some((version, text(after)));
            played(&text(&[1, 2, 3]), &lines, version, 24).ticks
        };
        assert_eq!(over(5), without(left), "{after:?}");
        // Once it has come, no swap takes it back.
        assert_eq!(over(36), whole, "{after:?}");
    }
}

/// A Control that the cue before had set and this one does not goes to where the list has it that had the last `Go` of
/// the others, or else to its `:default` (CUE-22).
#[test]
fn what_a_cue_does_not_set_goes_to_another_list() {
    let lists = "\
(Cues M (Cue 1 :set {v 1.0}) (Cue 2 :set {w 1.0}))
(Cues A (Cue 1 :set {w 0.5}))
(Cues B (Cue 1 :set {w 0.75}))";
    let of = |lines: &[(u64, &str)]| rehearsed(&with(&of_two(lists), lines), 8);
    let cases: [(&[(u64, &str)], &str); 4] = [
        (&[], "w 0.25"),
        (&[(1, "(Go B)")], "w 0.75"),
        (&[(1, "(Go A)"), (2, "(Go B)")], "w 0.75"),
        (&[(1, "(Go B)"), (2, "(Go A)")], "w 0.5"),
    ];
    for (others, by_hand) in cases {
        let begins = [others, &[(4, "(Go M :cue 2)")]].concat();
        let goes_back = of(&[&begins[..], &[(8, "(Go M :cue 1)")]].concat());
        let by_hand = of(&[&begins[..], &[(8, by_hand), (8, "v 1.0")]].concat());
        assert_eq!(goes_back, by_hand, "{others:?}");
        assert_ne!(goes_back[3], goes_back[7]);
    }
}

/// A control of the desk that turns takes a fader from one bound of its `:range` to the other (CUE-40).
#[test]
fn a_control_of_the_desk_goes_from_bound_to_bound() {
    let text = "\
(Control w :default 0.0 :range [-2 6])
(Bindings Desk (Bind (midi-cc 1) w))
(control w)";
    let of = |line: &str| rehearsed(&with(text, &[(2, line)]), 4);
    for (turned, by_hand) in [("0", "-2.0"), ("0.25", "0.0"), ("0.5", "2.0"), ("1", "6.0")] {
        let by_hand = of(&format!("w {by_hand}"));
        assert_eq!(of(&format!("Desk (midi-cc 1) {turned}")), by_hand);
    }
}

/// What gives a Control no value it could take: two fail, and two are not finite.
const NOTHING: &[&str] = &[
    "(at! [0.5] 4)",
    "(raise \"none\")",
    "(/ 1.0 0.0)",
    "(/ 0.0 0.0)",
];

/// Where the value for a fader has none, or one that is not finite, nothing happens at this fader and everything else as
/// if it did not stand there (CUE-62); each one is told with its line when a `Go` asks for it (CUE-65).
#[test]
fn a_value_that_fails_moves_its_own_fader_not() {
    let lines = [(1, "(Go M)"), (9, "(Go M)"), (30, "(Go M)")];
    let list = |set: &str| {
        of_two(&format!(
            "(Cues M (Cue 1 :set {{w 0.75 v 1.0}} :fade 0.05)\n (Cue 2 :set {{{set}w 0.5}} :fade 0.1)\n (Cue 3 :set {{v 0.5}}))"
        ))
    };
    let without = played(&list(""), &lines, None, 24);
    assert_eq!(without.dropped, []);
    for broken in NOTHING {
        let stage = played(&list(&format!("v {broken} ")), &lines, None, 24);
        assert_eq!(stage.ticks, without.ticks, "{broken}");
        assert_eq!(stage.desk, without.desk, "{broken}");
        assert_eq!(stage.dropped, [(broken.to_string(), 4)]);
    }
}

/// A time behind `:fade` that has no value, or one that is not finite, is as if it did not stand there (CUE-63), and is
/// told (CUE-65).
#[test]
fn a_time_that_fails_is_none() {
    let list = |fade: &str| of_one(&format!("(Cues M\n (Cue 1 :set {{w 0.75}} {fade}))"));
    let without = played(&list(""), &[(3, "(Go M)")], None, 12);
    for broken in ["(at! [0.5] 4)", "(raise \"none\")", "(/ 1.0 0.0)"] {
        let stage = played(
            &list(&format!(":fade {broken}")),
            &[(3, "(Go M)")],
            None,
            12,
        );
        assert_eq!(stage.ticks, without.ticks, "{broken}");
        assert_eq!(stage.dropped, [(broken.to_string(), 3)]);
    }
}

/// A `Send` whose value fails sends nothing, and the others beside it do (CUE-64); it is told when its time comes
/// (CUE-65).
#[test]
fn a_send_without_a_value_sends_nothing() {
    let show = |of: &str| {
        format!(
            "(OscOut hall :address \"127.0.0.1\" :port 9000)
(Cues M (Cue 1 :fade 0.05
 :do [{of}(Send hall (osc \"/light\" 0.5))]
 :then [{of}(Send hall (osc \"/dark\"))]))
0"
        )
    };
    let lines = [(3, "(Go M)")];
    let without = played(&show(""), &lines, None, 8);
    let broken = "(at! [(osc \"/no\")] 4)";
    let stage = played(&show(&format!("(Send hall {broken}) ")), &lines, None, 8);
    assert!(stage.sent.len() == 2 && stage.sent == without.sent);
    let told = [(broken.to_string(), 3), (broken.to_string(), 4)];
    assert_eq!(stage.dropped, told);
}

/// A version that heals the value of the active cue moves its fader as a `Go` does that says so, and one that breaks it
/// moves nothing (CUE-52, CUE-62).
#[test]
fn a_version_heals_a_value_that_failed() {
    let list = |set: &str| format!("(Cues M :update-fade 0.1 (Cue 1 :set {{w 0.5 {set}}}))");
    let (whole, without) = (list("v 0.75"), list(""));
    for broken in NOTHING {
        let broken = list(&format!("v {broken}"));
        let healed = over_a_swap([&broken, &whole], &[(1, "(Go M)")], 6);
        let set = over_a_swap([&without, &whole], &[(1, "(Go M)")], 6);
        assert_eq!(healed, set, "{broken}");
        let (ticks, _) = over_a_swap([&whole, &broken], &[(1, "(Go M)")], 6);
        let (stands, _) = over_a_swap([&whole, &whole], &[(1, "(Go M)")], 6);
        assert_eq!(ticks, stands, "{broken}");
    }
}

/// A control that turns goes from bound to bound: where one of them has no value, the fader stays and that bound is told
/// (CUE-62, CUE-65), and a version that heals it finds the fader where it was.
#[test]
fn a_control_without_a_bound_moves_nothing() {
    let show = |range: &str| {
        format!(
            "(Control w :default 0.25\n :range {range})
(Bindings Desk (Bind (midi-cc 1) w))\n(control w)"
        )
    };
    let whole = show("[0.0 1.0]");
    let turns = [(7, "Desk (midi-cc 1) 1.0")];
    let without = played(&whole, &[], None, 12);
    for broken in ["(at! [0.0] 4)", "(raise \"none\")"] {
        for range in [format!("[{broken} 1.0]"), format!("[0.0 {broken}]")] {
            let healed = Some((12, whole.clone()));
            let stage = played(&show(&range), &turns, healed, 12);
            assert_eq!(stage.ticks, without.ticks, "{range}");
            assert_eq!(stage.dropped, [(broken.to_string(), 2)], "{range}");
        }
    }
    let stage = played(&whole, &turns, None, 12);
    assert_ne!(stage.ticks, without.ticks);
}

/// Whoever performs a program tells it too, each with the file and the line in it where it stands (CUE-65).
#[test]
fn a_performance_tells_what_gave_nothing() {
    let file = |name: &str, text: &str| File {
        name: name.to_string(),
        text: text.to_string(),
    };
    let main = "(use looks)\n(Cues M (Cue 1 :set {w (half)} :fade (raise \"{none}\")))
(Control w :default 0.0)\n(control w)";
    let looks = "(module looks)\n(defop half [] -> Float (at! [0.5] 4))";
    let project = Project::new(file("a.fuga", main), vec![file("looks.fuga", looks)]).unwrap();
    let (send, lines) = channel();
    send.send(Ok("(Go M)".to_string())).unwrap();
    let performance = Performance {
        size: Size::Unknown,
        keeps_up: false,
        ticks: Some(6),
        lines: &lines,
        writes: false,
        changes: None,
        confirm: false,
    };
    let mut dropped = Vec::new();
    let mut hear = |of: Told| {
        if let Told::Dropped {
            expression,
            file,
            line,
        } = of
        {
            dropped.push((expression, file, line));
        }
        Ok(())
    };
    perform(&project, &performance, None, in_short, None, &mut hear).unwrap();
    let at = |of: &str| (of.to_string(), "a.fuga".to_string(), 2);
    dropped.sort();
    assert_eq!(dropped, [at("(half)"), at("(raise \"{none}\")")]);
}

/// A program whose cue fades a Control with a `lerp` of its own, in 0.2 s.
fn of_a_place(mixed: &str) -> String {
    format!(
        "(defrecord Lage (x Float))
(instance Lerp Lage (lerp [a b w] {mixed}))
(Control lage :default (Lage :x 0.25))
(Cues M (Cue 1 :set {{lage (Lage :x 1.0)}} :fade 0.2))
(let [l (control lage)] l.x)"
    )
}

/// What a `lerp` can say that gives no value, or none that is finite. One that mixes with itself comes to no end.
const NO_PLACE: [&str; 7] = [
    "_",
    "(raise \"nothing\")",
    "(at! [a] 4)",
    "(mix a b w)",
    "(if (< w 2.0) (mix b a w) b)",
    "(Lage :x (/ 1.0 0.0))",
    "(Lage :x (/ 0.0 0.0))",
];

/// A fade mixes with the instance of `Lerp` of the type (CUE-24). Where that gives no value, or none that is finite, the
/// Control stays where it is, and the fade goes on (CUE-66).
#[test]
fn a_fade_goes_on_where_it_gives_no_value() {
    let fade = |mixed: &str| rehearsed(&with(&of_a_place(mixed), &[(1, "(Go M)")]), 16);
    let halves = |first: &str, second: &str| fade(&format!("(if (< w 0.5) {first} {second})"));
    let (stays, whole) = (fade("a"), fade("(Lage :x w)"));
    assert_ne!(values(&stays), values(&whole));
    for nothing in NO_PLACE {
        assert_eq!(values(&fade(nothing)), values(&stays), "{nothing}");
        let late = halves(nothing, "(Lage :x w)");
        let set = halves("a", "(Lage :x w)");
        assert_eq!(values(&late), values(&set), "{nothing}");
        // Where it stops on the way it stands until the time is over.
        let stuck = halves("(Lage :x w)", nothing);
        let (stuck, whole) = (values(&stuck), values(&whole));
        let same = (0..16).take_while(|&k| stuck[k] == whole[k]).count();
        let stands = (same..16).take_while(|&k| stuck[k] == stuck[same]);
        let over = same + stands.count();
        assert!(1 < same && same + 1 < over && over < 16, "{nothing}");
        assert_eq!(stuck[over..], whole[over..], "{nothing}");
    }
}

/// A version whose `lerp` gives nothing comes while the fade runs: the show goes on, the Control stays where it is, and
/// what heals the `lerp` brings it where the fade is by then (CUE-66).
#[test]
fn a_version_that_breaks_a_fade_ends_no_show() {
    let whole = of_a_place("(Lage :x w)");
    let go = [(1, "(Go M)")];
    let without = played(&whole, &go, None, 16);
    for nothing in NO_PLACE {
        let broken = of_a_place(nothing);
        let stage = played(&whole, &go, Some((9, broken.clone())), 16);
        assert_eq!(stage.refused, [""; 0], "{nothing}");
        let (ticks, set) = (values(&stage.ticks), values(&without.ticks));
        let same = (0..16).take_while(|&k| ticks[k] == set[k]).count();
        assert!(1 < same && same < 15, "{nothing}");
        assert_eq!(ticks[same], ticks[same + 1], "{nothing}");
        assert_eq!(ticks.last(), set.last(), "{nothing}");
        let healed = played(&broken, &go, Some((9, whole.clone())), 16);
        assert_eq!(values(&healed.ticks)[7..], set[7..], "{nothing}");
    }
}
