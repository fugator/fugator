//! What an island in the clock of samples gives to an output for sound (DEVICE-76), as a host gets it. What a program
//! gives is not stated here (AGENTS.md rule 30): the samples of an output are held against the events that the same tick
//! sends, against another program or against the same one without a line.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Duration;

use fugator::kernel::Blocks;
use fugator::media::{SECOND, Samples, Stretch};
use fugator::medium::{Inside, Medium};
use fugator::play::{Change, Host, Incoming, New, begins_at, play, play_in_blocks};
use fugator::{Finding, Outcome, Program, Tick, Value};

/// A host without a clock.
#[derive(Default)]
struct Stage<'l> {
    lines: Vec<(u64, &'l str)>,
    /// Another version, and the tick of `show` from which on it is there.
    version: Option<(u64, String)>,
    /// Whether it comes also where cells are lost.
    confirms: bool,
    /// How many ticks of `show` there are, and the one that is computed.
    ends: u64,
    now: u64,
    ticks: Vec<Tick>,
    /// What the outputs for sound get, each by its name, and in which tick of `show`.
    samples: Vec<(u64, String, Samples)>,
    /// Whether the microphones hear something, and what they were asked for.
    hears: bool,
    /// Whether they say too few samples at a time.
    lacks: bool,
    asked: Vec<(u64, String, Stretch)>,
    /// The sources that the program has read while nothing stood in them, and in which tick of `show`.
    used: Vec<(u64, Vec<String>)>,
    /// What stands in the files of sources from a tick of `show` on: how many samples there are, or that no one can read
    /// it.
    files: Vec<(u64, &'l str, Option<i64>)>,
}

/// A sound that says of each sample which one it is.
#[derive(Debug)]
struct Counts;

impl Inside for Counts {
    fn sample(&self, number: u64, rate: u32, _: bool) -> Option<[f32; 2]> {
        Some([number as f32 / rate as f32, -(number as f32)])
    }
}

/// What a microphone hears for the tick of this number of an island.
fn hummed(k: i128) -> [f32; 2] {
    [(k % 1_009) as f32 / 1_009.0, -((k % 991) as f32) / 991.0]
}

impl Host for Stage<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        let now = self.lines.iter().filter(|(of, _)| *of == k);
        let lines = now.map(|of| Incoming::Line(of.1.to_string()));
        let files = self.files.iter().filter(|(of, ..)| *of == k);
        let files = files.map(|(_, name, many)| {
            let lasts = |many: i64| many * (SECOND / 6_000) as i64;
            let medium = many.map(|many| Medium::sound(lasts(many), Arc::new(Counts)));
            Incoming::Medium(name.to_string(), medium)
        });
        (k < self.ends).then(|| lines.chain(files).collect())
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn uses(&mut self, sources: Vec<&str>) {
        let sources = sources.into_iter().map(str::to_string);
        self.used.push((self.now, sources.collect()));
    }

    fn hears(&mut self, microphone: &str, ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        self.asked.push((self.now, microphone.to_string(), ticks));
        let first = ticks.at * i128::from(ticks.rate) / SECOND;
        let many = if self.lacks {
            ticks.count * 2 / 3
        } else {
            ticks.count
        };
        let all = (first..first + many as i128).map(hummed);
        self.hears.then(|| all.collect())
    }

    fn samples(&mut self, output: &str, samples: Samples) {
        self.samples.push((self.now, output.to_string(), samples));
    }

    fn changes(&mut self) -> Option<New> {
        let now = self.now;
        let (_, text) = self.version.take_if(|of| of.0 <= now)?;
        let confirm = self.confirms;
        Some(New { text, confirm })
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        let is_there = matches!(change, Change::Swapped { .. });
        assert!(is_there, "{change:?} {findings:?}");
    }
}

/// Plays a program for so many ticks of `show`.
fn played<'l>(
    text: &str,
    lines: &[(u64, &'l str)],
    version: Option<(u64, &str)>,
    ends: u64,
) -> Stage<'l> {
    played_on(Stage::default(), text, lines, version, ends)
}

/// The same with microphones that hear something.
fn hummed_at<'l>(
    text: &str,
    lines: &[(u64, &'l str)],
    version: Option<(u64, &str)>,
    ends: u64,
) -> Stage<'l> {
    let stage = Stage {
        hears: true,
        ..Stage::default()
    };
    played_on(stage, text, lines, version, ends)
}

fn played_on<'l>(
    stage: Stage<'l>,
    text: &str,
    lines: &[(u64, &'l str)],
    version: Option<(u64, &str)>,
    ends: u64,
) -> Stage<'l> {
    let mut stage = Stage {
        lines: lines.to_vec(),
        version: version.map(|(k, text)| (k, text.to_string())),
        ends,
        ..stage
    };
    let outcome = play(&Program::new(text), None, &mut stage);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    assert_eq!(stage.version, None);
    stage
}

fn begins(k: u64) -> i128 {
    i128::from(k) * SECOND / 120
}

/// What an output plays in the end: each sample by its number, and whether it is silent. What comes again counts.
/// A sample that a tick did not give is not there.
fn heard(stage: &Stage<'_>, output: &str) -> BTreeMap<i128, ([f32; 2], bool)> {
    let mut heard = BTreeMap::new();
    for (k, _, of) in stage.samples.iter().filter(|(_, name, _)| name == output) {
        let rate = i128::from(of.rate);
        assert_eq!(of.given, begins(*k), "it comes with a tick of show");
        assert!(of.at >= of.given);
        assert_eq!(of.at * rate % SECOND, 0);
        let first = of.at * rate / SECOND;
        heard.split_off(&first);
        let samples = (first..).zip(&of.samples);
        heard.extend(samples.filter_map(|(k, sample)| Some((k, ((*sample)?, of.is_silent)))));
    }
    heard
}

/// The numbers in the values of `main`, one tick after the other.
fn events(stage: &Stage<'_>) -> Vec<f32> {
    let ticks = stage.ticks.iter().filter_map(|tick| tick.value.as_ref());
    let mut all = Vec::new();
    for value in ticks {
        let Value::Events(events) = value else {
            panic!("{value:?}")
        };
        all.extend(events.values.iter().map(|event| match event {
            Value::Float(x) => *x,
            other => panic!("{other:?}"),
        }));
    }
    all
}

/// An island that computes a sound `x` with this in its body, and sends events to `main`.
fn island(clock: &str, gives: &str) -> String {
    format!(
        "\
(AudioOut boxen)
(AudioOut other :device \"other\")
(defisland klang {clock} :out [(all (Events Float))]
  (let [n (+ (prev n 0.0) 1.0)
        x (- (fract (* n 0.0317)) 0.5)]
    {gives}))
(for-each [e (port klang all)] e)"
    )
}

const CLOCK: &str = ":tick 6000 :block 32";

/// DEVICE-76, DEVICE-77: each tick gives a sample, the same for both sides where it is a number. Of several times the last
/// one counts (DEVICE-65).
#[test]
fn an_output_gets_each_sample_that_an_island_gives() {
    let text = island(CLOCK, "(output boxen 2.0) (output boxen x) (send x -> all)");
    let stage = played(&text, &[], None, 24);
    let (heard, sent) = (heard(&stage, "boxen"), events(&stage));
    assert!(sent.len() > 1_000, "{}", sent.len());
    // They come without a gap, and no later than the time that they are for.
    assert!(heard.keys().copied().eq(0..heard.len() as i128));
    assert!(heard.len() >= 24 * 6_000 / 120);
    let samples = heard.values().copied();
    assert!(samples.zip(&sent).all(|(is, &x)| is == ([x; 2], false)));
    assert!(
        stage
            .samples
            .iter()
            .all(|of| of.1 == "boxen" && (of.2.rate, of.2.block) == (6_000, 32))
    );
}

/// STEREO-56.
#[test]
fn a_stereo_is_a_sample_for_two_sides() {
    let one = island(CLOCK, "(output boxen x) (output other (* 0.5 x))");
    let both = island(CLOCK, "(output boxen (stereo x (* 0.5 x)))");
    let (one, both) = (played(&one, &[], None, 12), played(&both, &[], None, 12));
    let [left, right] = ["boxen", "other"].map(|name| heard(&one, name));
    let sides = left.values().zip(right.values());
    let sides: Vec<_> = sides.map(|(left, right)| [left.0[0], right.0[0]]).collect();
    let both = heard(&both, "boxen");
    assert!(both.values().map(|of| of.0).eq(sides));
}

/// Where a tick gives nothing to an output, it has no sample there (DEVICE-64).
#[test]
fn a_tick_that_gives_nothing_has_no_sample() {
    let text = island(CLOCK, "(output other x) (when (> x 0.1) (output boxen x))");
    let stage = played(&text, &[], None, 24);
    let mut all = heard(&stage, "other");
    all.retain(|_, (sides, _)| sides[0] > 0.1);
    assert!(all.len() > 100);
    assert_eq!(heard(&stage, "boxen"), all);
}

/// However short its blocks are, and however many of them give nothing, an output gets what an island gives at once with each
/// tick of `show`.
#[test]
fn what_a_tick_brings_comes_at_once() {
    let gives = "(when (< (fract (* n 0.25)) 0.4) (output boxen x))";
    for clock in [CLOCK, ":tick 6000 :block 1"] {
        let stage = played(&island(clock, gives), &[], None, 24);
        let ticks: Vec<u64> = stage.samples.iter().map(|of| of.0).collect();
        assert!(ticks.is_sorted_by(|a, b| a < b), "{clock}: {ticks:?}");
        let samples = heard(&stage, "boxen").len();
        assert!((400..800).contains(&samples), "{samples}");
    }
}

/// Over a swap an island goes on, and so does what it gives.
#[test]
fn samples_go_on_over_a_swap() {
    let text = island(CLOCK, "(output boxen x)");
    let other = text.replace("(for-each [e (port klang all)] e)", "1.0");
    let with = played(&text, &[], Some((9, &other)), 24);
    let without = played(&text, &[], None, 24);
    assert_ne!(with.ticks, without.ticks);
    assert_eq!(heard(&with, "boxen"), heard(&without, "boxen"));
    // A version without it gives nothing.
    let silent = other.replace("(output boxen x)", "(send x -> all)");
    let ends = played(&text, &[], Some((9, &silent)), 24);
    let last = ends.samples.last().unwrap().0;
    assert!((9..12).contains(&last), "{last}");
}

/// From the tick of a `Panic` on every output for sound is silent, and from the next one on it is heard again (CUE-49);
/// meanwhile the program computes the same (CUE-50).
#[test]
fn panic_is_silent_at_once() {
    // A block lasts longer than two ticks of `show`, so that every `Panic` comes in the middle of one.
    for clock in [CLOCK, ":tick 6000 :block 120"] {
        let text = island(clock, "(output boxen x)");
        let panics = [7, 8, 20, 31];
        let lines = panics.map(|k| (k, "(Panic)"));
        let with = heard(&played(&text, &lines, None, 48), "boxen");
        let without = heard(&played(&text, &[], None, 48), "boxen");
        assert_eq!(with.len(), without.len());
        for (n, (sides, is_silent)) in with {
            assert_eq!((sides, false), without[&n]);
            let at = |k: &&u64| begins(**k) <= n * SECOND / 6_000;
            let is_dark = panics.iter().filter(at).count() % 2 == 1;
            assert_eq!(is_silent, is_dark, "{clock} {n}");
        }
    }
}

/// Each sample lies in the clock of its island, wherever the run begins its ticks.
#[test]
fn samples_have_the_rate_of_their_island() {
    let text = island(":tick 44100 :block 256", "(output boxen x)");
    let stage = played(&text, &[], None, 12);
    assert!(stage.samples.iter().all(|of| of.2.rate == 44_100));
    let lasts = Duration::from_secs_f64(heard(&stage, "boxen").len() as f64 / 44_100.0);
    assert!(lasts >= begins_at(12) && lasts < begins_at(13));
}

/// An island that gives what it reads of a microphone to an output.
fn hears(clock: &str, options: &str, reads: &str) -> String {
    format!(
        "\
(AudioIn mic{options})
(AudioOut boxen)
(defop ton [] -> {of} (port mic audio))
(defisland klang {clock} :in [(audio {of} :from mic)] (output boxen {reads}))",
        of = if options.contains("2") {
            "Stereo"
        } else {
            "Float"
        }
    )
}

/// DEVICE-20: each tick of an island in the clock of samples reads a sample of its own, with one channel the left one as
/// a number, however it comes to it.
#[test]
fn an_island_hears_each_sample_of_a_microphone() {
    for (options, is_mono) in [("", true), (" :channels 2", false)] {
        for reads in ["audio", "(port mic audio)", "(ton)"] {
            let stage = hummed_at(&hears(CLOCK, options, reads), &[], None, 24);
            let heard = heard(&stage, "boxen");
            assert!(heard.len() >= 24 * 6_000 / 120);
            for (&k, &(sample, _)) in &heard {
                let [left, right] = hummed(k);
                let right = if is_mono { left } else { right };
                assert_eq!(sample, [left, right], "{options} {reads} {k}");
            }
        }
    }
}

/// The host is asked for the ticks that come next, once for each, before they compute.
#[test]
fn a_microphone_is_asked_for_each_tick_once() {
    let text = "\
(AudioIn mic)
(AudioIn other :device \"other\")
(defisland a :tick 6000 :block 32 :out [(l Float :init 0.0)] (send (port mic audio) -> l))
(defisland b :tick 44100 :block 441 :out [(l Float :init 0.0)] (send (port mic audio) -> l))
(defisland c :tick 60 :out [(l Float :init 0.0)] (send (port mic level) -> l))
(port other level)";
    let stage = played(text, &[], None, 48);
    assert!(stage.asked.iter().all(|(_, name, _)| name == "mic"));
    for (rate, block) in [(6_000, 32), (44_100, 441)] {
        let asked = stage.asked.iter().filter(|(.., of)| of.rate == rate);
        let mut next = 0;
        for (k, _, of) in asked {
            let at = |tick: usize| tick as i128 * SECOND / i128::from(rate);
            assert_eq!((of.at, of.count % block), (at(next), 0));
            next += of.count;
            // The last block begins in this tick of `show`.
            assert!((at(next - block), at(next)) < (begins(k + 1), i128::MAX));
            assert!(at(next) >= begins(k + 1));
        }
        assert!(next as u64 >= 48 * u64::from(rate) / 120);
    }
}

/// DEVICE-37, DEVICE-43: where a microphone hears nothing, or is gone for the program, an island reads what it does before
/// the first sample.
#[test]
fn a_microphone_that_is_gone_is_silent_for_an_island() {
    let text = hears(CLOCK, " :channels 2", "audio");
    let mute = heard(&played(&text, &[], None, 24), "boxen");
    let lines = [(9, "mic :gone"), (17, "mic :back")];
    let heard = heard(&hummed_at(&text, &lines, None, 24), "boxen");
    assert!(heard.keys().eq(mute.keys()));
    let is_mute = |k: i128| heard[&k] == mute[&k];
    // A block computes from the tick of `show` on in which it begins.
    for k in heard.keys().copied().filter(|k| *k > 0) {
        let begins = k / 32 * 32 * 120 / 6_000;
        assert_eq!(is_mute(k), (9..17).contains(&begins), "{k}");
    }
}

/// PORT-03: as events a port brings one for each `send`, and a microphone sends nothing; so it makes no difference to that
/// whether it hears.
#[test]
fn a_microphone_brings_no_events() {
    let counted = "(* 0.5 (float (count audio)))";
    let text = hears(CLOCK, "", counted).replace(":from mic", ":from mic :read :all");
    assert!(text.contains(":read :all"));
    let hears = heard(&hummed_at(&text, &[], None, 24), "boxen");
    assert!(!hears.is_empty());
    assert_eq!(hears, heard(&played(&text, &[], None, 24), "boxen"));
}

/// Over a swap an island hears on without a gap; a microphone that is another one now says nothing before the host has
/// opened it (DEVICE-54).
#[test]
fn a_swap_goes_on_hearing() {
    let text = hears(CLOCK, "", "audio");
    let version = hears(CLOCK, "", "(* 1.0 audio)");
    let stage = hummed_at(&text, &[], Some((10, &version)), 24);
    let all = heard(&stage, "boxen");
    assert!(all.iter().all(|(&k, of)| of.0 == [hummed(k)[0]; 2]));
    let asked = |stage: &Stage<'_>| stage.asked.iter().map(|of| of.0).collect::<Vec<_>>();
    assert!(asked(&stage).iter().copied().eq(0..24));

    let version = hears(CLOCK, " :device \"other\"", "audio");
    let stage = hummed_at(&text, &[], Some((10, &version)), 24);
    let asked = asked(&stage);
    let missing: Vec<u64> = (0..24).filter(|k| !asked.contains(k)).collect();
    assert_eq!(missing.len(), 1, "{asked:?}");
}

/// Its samples may be computed one after the other as a kernel (`Blocks::samples`), and that changes no bit: neither
/// where a microphone goes and comes back or says too few samples, nor over a swap, nor where it is read only now and
/// then.
#[test]
fn an_island_hears_the_same_with_a_kernel() {
    let lines = vec![
        (5, "mic level 0.3"),
        (9, "mic :gone"),
        (17, "mic :back"),
        (19, "mic level 0.6"),
    ];
    let mono = [
        "audio",
        "(let [y (+ (* 0.9 (prev y 0.0)) (* 0.1 audio))] y)",
        "(* audio (port mic level))",
        "(if (> audio 0.5) (let [n (+ (prev n 0.0) 0.001)] n) audio)",
        "(if (pulse-every 7) audio 0.0)",
        "(every-when (> audio 0.4) audio)",
        "(reset-when (< audio 0.01) (let [y (+ (* 0.5 (prev y 0.0)) audio)] y))",
        "(+ audio (port mic audio))",
        "(if (ok? mic) audio 0.25)",
        "(- audio (prev audio 0.0))",
        // Where it hears nothing the reader begins with a value of its own, which has to be silent (FILE-19).
        "(port mic audio :init 0.0)",
        "(port mic audio :init 0.3)",
        "(port mic audio :init (port mic level))",
        "(port mic audio :init (* 0.0 (port mic level)))",
        "(let [n (+ (prev n 0.0) 0.001)] (port mic audio :init n))",
        "(let [n (+ (prev n 0.0) 0.001)] (if (> n 1.2) (port mic audio :init 0.3) n))",
    ];
    let stereo = [
        "audio",
        "(port mic audio :init (stereo 0.0 0.0))",
        "(port mic audio :init (stereo 0.0 0.3))",
        "(stereo audio.right audio.left)",
        "(let [y (+ (* 0.9 (prev y 0.0)) (* 0.1 audio.left))] (stereo y audio.right))",
    ];
    let channels = [("", &mono[..]), (" :channels 2", &stereo[..])];
    for clock in [CLOCK, ":tick 12000 :block 200"] {
        for (options, all) in channels {
            for (k, reads) in all.iter().enumerate() {
                let text = hears(clock, options, reads);
                let version = hears(clock, options, all[(k + 1) % all.len()]);
                for (hears, lacks) in [(true, false), (true, true), (false, false)] {
                    let stage = || Stage {
                        lines: lines.clone(),
                        hears,
                        lacks,
                        ..Stage::default()
                    };
                    is_the_same_with_a_kernel(&text, &version, &stage);
                }
            }
        }
    }
}

/// The same for the samples of a file, which comes in while the program plays, changes and goes; and for the time since
/// the last event (FILE-17), which a `reset-when` takes away and a branch that is not taken holds up.
#[test]
fn an_island_plays_a_file_the_same_with_a_kernel() {
    let bodies = [
        "(audio a)",
        "(+ (* 0.5 (audio a)) (audio b))",
        "(audio b :on (port ctl e))",
        "(audio c :on (port ctl e))",
        "(let [x (audio a)] (if (> x.left 0.05) x (silence)))",
        "(let [x (audio a) y (+ (* 0.9 (prev y 0.0)) (* 0.1 x.left))] (stereo y x.right))",
        "(reset-when (pulse-every 333) (audio b :on (port ctl e)))",
        "(if (< (mod n 500) 250) (audio b :on (port ctl e)) (silence))",
        "(if (< (mod n 500) 250) (reset-when (= (mod n 90) 7) (audio b :on (port ctl e))) (audio a))",
        "(if (ended? a) (audio b) (audio a))",
        "(if (ended? b) (audio b) (silence))",
        "(if (ended? a (seconds 0.05)) (audio b) (silence))",
        "(stereo (seconds (duration a)) 0.0)",
        "(let [x (half (audio b))] (stereo x.right x.left))",
        "(every-when (pulse-every 3) (audio b))",
        "(audio a (seconds (/ (float (mod n 700)) 6000.0)))",
        // At a time that another one follows in each sample: forwards, backwards, at another speed, before the beginning.
        "(let [t (+ (prev t (seconds 0.0)) tick-dt)] (audio a t))",
        "(let [t (- (prev t (seconds 0.2)) tick-dt)] (audio b t))",
        "(let [t (+ (prev t (seconds -0.04)) (seconds (* 1.37 (seconds tick-dt))))] (audio a t))",
        "(let [t (if (= (mod n 700) 0) (seconds 0.0) (+ (prev t (seconds 0.0)) tick-dt))] (audio b t))",
        "(let [s (every-when (= (mod n 700) 1) now)] (audio a (- now s)))",
        "(audio a (seconds (/ (float (/ n 50)) 120.0)))",
        "(if (< n 1500) (silence) (audio d (seconds (/ (float (mod n 400)) 6000.0))))",
        "(if (ended? a (seconds (/ (float n) 6000.0))) (audio b) (silence))",
        "(if (ended? b (seconds (/ (float n) 6000.0))) (audio a) (audio b))",
        "(if (ended? d (seconds (/ (float (mod n 400)) 6000.0))) (audio a) (audio d))",
        "(let [t (if (= (mod n 700) 0) (seconds 0.0) (+ (prev t (seconds 0.0)) tick-dt))] (if (ended? a t) (audio b) (silence)))",
        "(audio a (seconds (* 0.01 (float (- (mod n 5) 2)))))",
        "(let [t (seconds (/ (float (mod n 500)) 6000.0))] (+ (audio a t) (* 0.5 (audio a t))))",
        // One side at one time, and one or both at another one.
        "(let [t (seconds (/ (float (mod n 500)) 6000.0)) x (audio a t) y (audio a (- (seconds 0.08) t))] (stereo x.left y.right))",
        "(let [t (seconds (/ (float (mod n 500)) 6000.0)) x (audio b t) y (audio b (- t))] (stereo (+ x.right y.left) y.right))",
        "(cloud (for-each [k (range 5)] (grain (* 0.01 (float k)))))",
        "(cloud (for-each [k (if (< (mod n 900) 500) [2 5 1] [1 2]) :key k] (grain (* 0.01 (float k)))))",
        // Beside a loop, and at a time that one computes.
        "(* (iterate 0.5 20 (fn [q i] (fract (+ (* q 3.0) (* 0.01 (float (+ n i))))))) (audio a (seconds (/ (float (mod n 700)) 6000.0))))",
        "(audio b (iterate (seconds 0.0) 20 (fn [q i] (+ q (seconds (* 0.0001 (float (mod (+ n i) 90))))))))",
        "(let [t (- (iterate now 9 (fn [q i] (+ q (seconds (* 0.01 (float (- (mod n 5) i))))))) (every-when (= (mod n 700) 1) now))] (+ (audio a t) (audio b (- t))))",
        // What is loaded only once it is read (FILE-40).
        "(if (< n 1500) (silence) (audio d))",
        "(if (= n 1234) (audio d) (audio a))",
        "(if (ended? d) (audio a) (silence))",
        "(if (= (mod n 900) 800) (stereo (seconds (duration d)) 0.0) (audio b))",
        "(if (< n 1100) (audio a) (audio d :on (port ctl e)))",
        "(every-when (= (mod n 700) 699) (audio d))",
    ];
    // Where `tick-dt` is shorter than a sample, `now` and what a file has played go on by the sample (ISLAND-28).
    let short = ":max-dt 0.0001 ";
    let of_short = [
        "(audio a)",
        "(audio b :on (port ctl e))",
        "(let [s (every-when (= (mod n 700) 1) now)] (audio b (- now s)))",
    ];
    let of_short = of_short.map(|body| format!("{short}{body}"));
    let all: Vec<&str> = bodies
        .into_iter()
        .chain(of_short.iter().map(|of| &**of))
        .collect();
    let text = |body: &str| {
        let (head, body) = match body.strip_prefix(short) {
            Some(body) => (short, body),
            None => ("", body),
        };
        format!(
            "\
(Sound a :file \"a.wav\" :watch true)
(Sound b :file \"b.wav\" :loop true :watch true)
(Sound c :file \"c.wav\" :watch true)
(Sound d :file \"d.wav\" :preload :on-use :watch true)
(AudioOut boxen)
(defisland ctl :tick 11 :out [(e (Events Int))] (send 1 -> e))
(defop half [(x Stereo)] -> Stereo (* 0.5 x))
(defop cloud [(all (List Stereo))] -> Stereo (fold (silence) all (fn [p q] (+ p q))))
(defop grain [(from Float)] -> Stereo
  (let [t (+ (prev t (seconds from)) tick-dt)
        at (if (> t (seconds 0.07)) (seconds (* 0.5 from)) t)]
    (* 0.2 (audio b at))))
(defisland klang :tick 6000 :block 200 {head}(let [n (+ (prev n 0) 1)] (output boxen {body})))"
        )
    };
    let files = vec![
        (0, "b", Some(377)),
        (3, "a", Some(600)),
        (11, "b", None),
        (14, "a", Some(1_200)),
        (15, "b", Some(500)),
        (15, "c", Some(100)),
        (18, "d", Some(300)),
    ];
    for (k, body) in all.iter().enumerate() {
        let version = text(all[(k + 1) % all.len()]);
        let stage = || Stage {
            files: files.clone(),
            ..Stage::default()
        };
        is_the_same_with_a_kernel(&text(body), &version, &stage);
    }
}

/// Plays a program, and another version of it behind that, in both ways on such a stage.
fn is_the_same_with_a_kernel<'l>(text: &str, version: &str, stage: &dyn Fn() -> Stage<'l>) {
    let [walked, at_once] = [false, true].map(|samples| {
        let mut stage = Stage {
            version: Some((20, version.to_string())),
            confirms: true,
            ends: 32,
            ..stage()
        };
        let blocks = Blocks {
            samples,
            ..Blocks::default()
        };
        let outcome = play_in_blocks(&Program::new(text), blocks, &mut stage);
        // A microphone does not begin with every value (FILE-19).
        let is_as_ever = matches!(outcome, Outcome::Values { .. }) && !stage.samples.is_empty();
        assert!(is_as_ever || text.contains(":init"), "{text} {outcome:?}");
        // Also what is not a number, or a zero with a sign, stands in it as it is.
        let (samples, ticks) = (&stage.samples, &stage.ticks);
        let samples = format!("{samples:?}");
        (samples, format!("{ticks:?} {outcome:?}"), stage.used)
    });
    assert!(walked == at_once, "{text}");
}
