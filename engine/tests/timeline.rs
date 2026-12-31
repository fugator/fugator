//! Relations between a `Timeline` and what its rules compare it with: a `lerp` between two Keys, a head and a marker
//! written by hand, the source that a clip plays, single heads in place of many, and itself in another version or in
//! another order (AGENTS.md rule 30). What a program gives is not stated here; the comparison with the model judges that.

#[path = "shared/device.rs"]
mod device;

use device::StepByStep;
use fugator::kernel::{Blocks, Device, Given, Kernel, Outside, Refusal};
use fugator::{
    Effect, Finding, Outcome, Program, Recording, Size, Tick, Value, run, run_in_blocks, run_on,
};

const TICKS: usize = 16;

fn answer(text: &str) -> Outcome {
    let program = Program {
        size: Size::Of(4, 2),
        ..Program::new(text)
    };
    run(&program, &Recording::of_block(text, TICKS))
}

fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn findings(text: &str) -> Vec<Finding> {
    match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    }
}

/// Conditions over the tick `t`, which counts from 1.
const CONDITIONS: [&str; 6] = [
    "true",
    "false",
    "(= t 4)",
    "(= (mod t 3) 0)",
    "(> t 6)",
    "(not (= (mod t 4) 1))",
];

/// LINE-09, LINE-11 to LINE-14, LINE-33: a track is a `lerp` from one Key to the next, with the curve of that one; of two
/// Keys at one time the later one holds there, and before the first and behind the last their values do.
#[test]
fn between_two_keys_a_track_is_a_lerp() {
    const VALUES: [[&str; 4]; 4] = [
        ["1.0", "-3.5", "0.1", "7.25"],
        ["0.0", "0.3", "1000000.0", "-0.0"],
        [
            "(vec2 0.1 2.0)",
            "(vec2 1.0 0.7)",
            "(vec2 0.0 0.0)",
            "(vec2 -5.0 3.0)",
        ],
        [
            "(rgb 1.0 0.2 0.1)",
            "(rgba 0.3 0.5 1.0 0.5)",
            "(rgb 1.0 1.0 1.0)",
            "(rgba 0.0 0.0 0.0 0.0)",
        ],
    ];
    for [a, b, c, d] in VALUES {
        for ease in ["", "in", "out", "in-out"] {
            let (option, curve) = match ease {
                "" => (String::new(), String::new()),
                _ => (format!(" :ease :{ease}"), format!("ease-{ease}")),
            };
            let of = |body: &str| {
                ticks(&format!(
                    "(Timeline t (Track a (Key 0:00 {a}) (Key 0:02 {b}{option}) (Key 2.0 {c}) (Key 0:04 {d}{option})))
                     (for-each [n (range 48)] (let [x (- (* 0.125 (float n)) 0.5)] {body}))"
                ))
            };
            let by_hand = format!(
                "(cond ((< x 0.0) {a}) ((< x 2.0) (lerp {a} {b} ({curve} (/ x 2.0))))
                       ((< x 4.0) (lerp {c} {d} ({curve} (/ (- x 2.0) 2.0)))) :else {d})"
            )
            .replace("( (/ x 2.0))", "(/ x 2.0)")
            .replace("( (/ (- x 2.0) 2.0))", "(/ (- x 2.0) 2.0)");
            assert_eq!(of("(track t.a (seconds x))"), of(&by_hand), "{by_hand}");
        }
    }
}

/// LINE-12, LINE-14: a value that does not go in a line stays until the next Key.
#[test]
fn a_value_without_a_line_stays_until_the_next_key() {
    for [a, b, c] in [
        ["1", "5", "-2"],
        ["true", "false", "true"],
        ["\"eins\"", "\"\"", "\"drei\""],
        ["(Hier)", "(Fern 3)", "(Fern 4)"],
        ["[1.0 2.0]", "[]", "[0.5]"],
        ["(seconds 1.0)", "(seconds 0.5)", "(seconds 0.0)"],
    ] {
        let of = |body: &str| {
            ticks(&format!(
                "(defenum Weg (Hier) (Fern Int))
                 (Timeline t (Track a (Key 0:01 {a}) (Key 0:02 {b} :ease :in) (Key 0:02 {c}) (Key 0:03 {b})))
                 (for-each [n (range 32)] (let [x (* 0.125 (float n))] {body}))"
            ))
        };
        let by_hand = format!("(cond ((< x 2.0) {a}) ((< x 3.0) {c}) :else {b})");
        assert_eq!(of("(track t.a (seconds x))"), of(&by_hand), "{a} {b} {c}");
    }
}

/// LINE-03, LINE-35: a time says the same in each way to write it.
#[test]
fn a_time_is_the_same_however_it_is_written() {
    let of = |time: &str| {
        ticks(&format!(
            "(Timeline t (Track a (Key 0 0.0) (Key {time} 1.0 :ease :out)) (Marker m {time}))
             (for-each [n (range 9)] (let [k (seconds (* 11.3 (float n)))] [(track t.a k) (if (passed? t.m k) 1.0 0.0)]))"
        ))
    };
    for ways in [
        ["1:00", "0:01:00", "60", "60.0"],
        ["1:07.50", "0:01:07.5", "67.5", "67.500"],
        ["0:59.1", "0:00:59.1", "59.1", "59.10"],
    ] {
        for way in ways {
            assert_eq!(of(way), of(ways[0]), "{way}");
        }
    }
}

/// The head on a timeline with one `Loop` from `BEGIN` to `END`, as LINE-21 to LINE-24 write it, step by step.
const HEAD: &str = "(defrecord Kopf (at Duration) (left Bool))
(defop innen [(k Duration)] -> Bool (and (>= k BEGIN) (< k END)))
(defop kopf [(run Bool) (to (Option Duration)) (leave Bool)] -> Duration
  (let [first (entered?)
        h (let [was (prev h (Kopf :at (seconds 0.0) :left false))
                now (if first was.at (if run (+ was.at tick-dt) was.at))
                goes (or leave was.left)
                back (and (innen was.at) (>= now END) (not goes))]
            (match to
              ((Some x) (Kopf :at x :left (and leave (innen x))))
              ((None) (if back (Kopf :at (+ BEGIN (- now END)) :left false)
                      (Kopf :at now :left (and goes (innen now)))))))]
    h.at))\n";

/// LINE-21 to LINE-24: a `playhead` is the head that the rules write step by step.
#[test]
fn a_head_goes_as_the_rules_say() {
    // How each `Loop` is written, and its two times as the head by hand reads them: three ticks are 0.05 s.
    const LOOPS: [[&str; 3]; 5] = [
        [
            "0:00.05 0.1",
            "(+ tick-dt tick-dt tick-dt)",
            "(let [half (+ tick-dt tick-dt tick-dt)] (+ half half))",
        ],
        ["0.0 0:00.078125", "(seconds 0.0)", "(seconds 0.078125)"],
        [
            "0.0234375 0.03125",
            "(seconds 0.0234375)",
            "(seconds 0.03125)",
        ],
        ["0.0625 0.140625", "(seconds 0.0625)", "(seconds 0.140625)"],
        ["5 6", "(seconds 5.0)", "(seconds 6.0)"],
    ];
    const JUMPS: [&str; 3] = [
        "(None)",
        "(if (= t 6) (Some (seconds 0.06)) (None))",
        "(if (= (mod t 5) 2) (Some (seconds (* 0.02 (float t)))) (None))",
    ];
    for (n, [times, a, b]) in LOOPS.into_iter().enumerate() {
        let head = HEAD.replace("BEGIN", a).replace("END", b);
        for (k, c) in CONDITIONS.iter().enumerate() {
            for leave in CONDITIONS {
                let to = JUMPS[(n + k) % JUMPS.len()];
                let of = |form: &str| {
                    ticks(&format!(
                        "{head}(Timeline s (Loop {times}))\n(let [t (+ (prev t 0) 1)] {form})"
                    ))
                };
                let by_hand = of(&format!("(kopf {c} {to} {leave})"));
                let head = format!("(playhead s :run {c} :to {to} :leave {leave})");
                assert_eq!(of(&head), by_hand, "{times} {head}");
            }
        }
    }
}

/// LINE-21 to LINE-24: what is left out is as if it stood there with what the rules take for it.
#[test]
fn an_option_left_out_is_its_default() {
    let of = |options: &str| {
        ticks(&format!(
            "(Timeline s (Loop 0:00.05 0:00.1))\n(let [t (+ (prev t 0) 1)] (playhead s {options}))"
        ))
    };
    let short = of("");
    for options in [
        ":run true",
        ":leave false",
        ":to (None)",
        ":leave (= t 0) :run (> t 0) :to (if (= t 0) (Some (seconds 9.0)) (None))",
    ] {
        assert_eq!(of(options), short, "{options}");
    }
}

/// LINE-26, LINE-27: a marker is passed between the place of the tick before and this one, or in one step where the head
/// jumped or begins.
#[test]
fn a_marker_is_passed_as_the_rules_say() {
    const PLACES: [&str; 5] = [
        "(playhead s)",
        "(playhead s :to (if (= (mod t 5) 0) (Some (seconds 0.04)) (None)))",
        "(seconds (* 0.03 (float (- 9 t))))",
        "(seconds (* 0.07 (float (mod t 4))))",
        "(playhead s :run (= (mod t 3) 0))",
    ];
    let mut passed = 0;
    for place in PLACES {
        for (marker, at) in [
            ("0", "(seconds 0.0)"),
            ("0:00.05", "(+ tick-dt tick-dt tick-dt)"),
            ("0.046875", "(seconds 0.046875)"),
            ("0:00.078125", "(seconds 0.078125)"),
            ("0.21875", "(seconds 0.21875)"),
            ("7", "(seconds 7.0)"),
        ] {
            let of = |form: &str| {
                ticks(&format!(
                    "(Timeline s (Marker m {marker}) (Loop 0.06 0.13))
                     (let [t (+ (prev t 0) 1) k {place}] {form})"
                ))
            };
            let by_hand = of(&format!(
                "(let [step (- k (prev k k)) far (+ tick-dt tick-dt tick-dt tick-dt)
                       jumps (or (= t 1) (> step far) (< step (- far)))
                       from (if jumps (- k tick-dt) (- k step))]
                   (and (< from {at}) (<= {at} k)))"
            ));
            let shown = of("(passed? s.m k)");
            assert_eq!(shown, by_hand, "{place} {marker}");
            passed += shown
                .iter()
                .filter(|tick| format!("{:?}", tick.value).contains("true"))
                .count();
        }
    }
    assert!(passed > 12, "{passed}");
}

/// LINE-21, LINE-26: a `playhead` and a `passed?` are state of their context, so that many beside each other are each one
/// of their own.
#[test]
fn many_heads_are_single_ones() {
    let text = |body: &str| {
        format!(
            "(Timeline s (Marker m 0:00.05) (Track a (Key 0 1.0) (Key 0.1 4.0)) (Loop 0.05 0.1))
             (defop zeigt [(t Int)] -> (List Float)
               (let [k (playhead s :run (not (= (mod t 3) 0)) :leave (= t 9))]
                 [(seconds k) (track s.a k) (if (passed? s.m k) 1.0 0.0)]))
             (let [t (+ (prev t 0) 1)] {body})"
        )
    };
    assert_eq!(
        ticks(&text("(for-each [k (range 4)] (zeigt (+ t (* k k))))")),
        ticks(&text(
            "[(zeigt t) (zeigt (+ t 1)) (zeigt (+ t 4)) (zeigt (+ t 9))]"
        )),
    );
}

/// LINE-02, LINE-14: the parts of a `Timeline` may stand in any order, and a swap to another order or to the same text
/// changes nothing.
#[test]
fn the_order_of_the_parts_says_nothing() {
    const PARTS: [&str; 4] = [
        "(Track a (Key 0 1.0) (Key 0.1 4.0 :ease :in))",
        "(Marker m 0:00.05)",
        "(Loop 0.05 0.1)",
        "(Track b (Key 0 1) (Key 0.07 2))",
    ];
    let of = |order: [usize; 4]| {
        format!(
            "(Timeline s {})\n(let [t (+ (prev t 0) 1) k (playhead s :run (not (= t 5)) :leave (= t 11))]
               [(seconds k) (track s.a k) (float (track s.b k)) (if (passed? s.m k) 1.0 0.0)])",
            order.map(|k| PARTS[k]).join(" ")
        )
    };
    let stays = ticks(&of([0, 1, 2, 3]));
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
        assert_eq!(ticks(&of(order)), stays, "{order:?}");
        for swap in 1..TICKS {
            let text = format!("{}\n;; === swap {swap}\n{}", of([0, 1, 2, 3]), of(order));
            assert_eq!(ticks(&text), stays, "{order:?} {swap}");
        }
    }
}

const FILES: &str = "(Image i :file \"a.png\") (Video f :file \"a.mp4\") (Sound s :file \"a.wav\") (AudioOut boxen)\n";
const SCRIPT: &str = "\n;; @ 0 i (Image :size 2 1)\n;; @ 0 f (Video :size 1 1 :fps 20 :duration 3.0)\n;; @ 0 s (Sound :duration 3.0)";

/// LINE-15, LINE-16, LINE-17, LINE-31: a clip shows its source at the time that is over since it began, and nothing
/// shows where none holds.
#[test]
fn a_clip_shows_its_source() {
    let of = |form: &str| {
        ticks(&format!(
            "{FILES}(Timeline t (Track v (Clip f 0:00.03125 :from 0.5 :until 0.09375) (Clip i 0.15625) (Clip f 0.203125 :from 1)))
             (let [k (playhead t)] {form}){SCRIPT}"
        ))
    };
    let by_hand =
        "(cond ((< k (seconds 0.03125)) (generate (rel 1.0) (fn [p] (rgba 0.0 0.0 0.0 0.0))))
        ((< k (seconds 0.09375)) (texture f (+ (- k (seconds 0.03125)) (seconds 0.5))))
        ((< k (seconds 0.15625)) (generate (rel 1.0) (fn [p] (rgba 0.0 0.0 0.0 0.0))))
        ((< k (seconds 0.203125)) (texture i))
        :else (texture f (+ (- k (seconds 0.203125)) (seconds 1.0))))";
    assert_eq!(of("(texture t.v k)"), of(by_hand));
}

/// LINE-17, RASTER-50: clips that lie over each other, each at some share, give a raster of colours as every other
/// one: times one it stays the same.
#[test]
fn clips_over_each_other_lie_in_a_raster() {
    let of = |form: &str| {
        ticks(&format!(
            "{FILES}(Timeline t (Track v (Clip f 0 :fade-in 3.0) (Clip i 0 :fade-in 7.0) (Clip f 0.0625 :from 1 :fade-in 0.7)))
             (let [k (playhead t)] {form}){SCRIPT}"
        ))
    };
    let shown = of("(texture t.v k)");
    assert_eq!(shown, of("(* 1.0 (texture t.v k))"));
    assert_ne!(shown[1].value, shown[8].value, "the clips fade in");
}

/// LINE-17, LINE-19, LINE-34: a picture that blends counts times its shares, lies over what is below it, and what comes
/// out of all is rounded once: as the formula that a program writes out with a number for each channel. So it is for
/// few texels and for many, however many threads compute them.
#[test]
fn a_blend_is_its_formula_written_out() {
    let over = |below: String, picture: &str, share: &str, channel: &str| {
        let times = |x: &str| match share {
            // It has two shares.
            "b" => format!("(* (* {picture}.{x} b) still)"),
            share => format!("(* {picture}.{x} {share})"),
        };
        let (x, cover) = (times(channel), times("a"));
        format!("(+ {x} (* {below} (- 1.0 {cover})))")
    };
    let channel = |of: &str| {
        let below = over("0.0".to_owned(), "first", "a", of);
        over(over(below, "second", "b", of), "third", "c", of)
    };
    let each = |channel: &dyn Fn(&str) -> String| ["r", "g", "b", "a"].map(channel).join(" ");
    let shown = format!(
        "(let [shown (texture t.v k)] [{}])",
        each(&|of| format!("shown.{of}"))
    );
    // A colour holds each channel in binary16, times an opacity of 1.0.
    let by_hand = format!(
        "[{}]",
        each(&|of| format!("(let [x (rgba {} 0.0 0.0 1.0)] x.r)", channel(of)))
    );
    // The way between two Keys from 0.0 to 1.0 is a share; one that goes down is exact at these places.
    let of = |form: &str, size: Size, ticks: usize, threads: usize| {
        let text = format!(
            "{FILES}(Timeline t (Track v (Clip f 0 :until 1 :fade-in 0.7) (Clip i 0.125 :until 0.4375 :fade-in 0.2 :fade-out 0.25)
                                (Clip f 0.25 :from 1 :fade-in 0.3)))
             (Timeline h (Track a (Key 0 0.0) (Key 0.7 1.0)) (Track b (Key 0.125 0.0) (Key 0.325 1.0))
                         (Track c (Key 0.25 0.0) (Key 0.55 1.0)))
             (let [n (+ (prev n 0) 1)
                   s (/ (float (* n {})) 32.0)
                   k (seconds s)
                   a (track h.a k) b (track h.b k) c (track h.c k)
                   still (clamp (* 4.0 (- 0.4375 s)) 0.0 1.0)
                   first (texture f k) second (texture i) third (texture f (+ k (seconds 0.75)))]
               {form}){SCRIPT}",
            TICKS / ticks
        );
        let program = Program {
            size,
            ..Program::new(&text)
        };
        let blocks = Blocks {
            threads,
            ..Blocks::default()
        };
        match run_in_blocks(&program, &Recording::of_block(&text, ticks), blocks) {
            Outcome::Values { ticks, .. } => ticks,
            other => panic!("{text}: {other:?}"),
        }
    };
    for (size, ticks) in [(Size::Of(4, 2), TICKS), (Size::Of(640, 421), 2)] {
        let by_hand = of(&by_hand, size, ticks, 1);
        for threads in [1, 2, 5] {
            // Without the texels in the message: they are many.
            assert!(
                of(&shown, size, ticks, threads) == by_hand,
                "{size:?} {threads}"
            );
        }
    }
}

/// A device that is asked and refuses.
#[derive(Default)]
struct Refuses {
    asked: usize,
}

impl Device for Refuses {
    fn texels(&mut self, _: &Kernel, _: &[u32], _: Outside<'_>) -> Result<Given, Refusal> {
        self.asked += 1;
        Err(Refusal::TooLarge)
    }
}

/// LINE-17, LINE-19, LINE-34: a device lays the pictures of a track over each other as the CPU does, by one kernel for as many
/// clips however their shares change, and where it refuses, the CPU does it. Where one clip shows or none, there is nothing to
/// compute.
#[test]
fn a_device_lays_clips_over_each_other() {
    let many =
        |clips: usize| "(Clip f 0 :until 1 :fade-in 0.7) (Clip i 0 :until 1)".repeat(clips / 2);
    for (clips, kernels) in [
        (&*many(32), 1),
        // They are too many for one kernel.
        (&*many(34), 0),
        ("(Clip f 0 :fade-in 0.7)", 1),
        ("(Clip i 0 :until 0.25 :fade-in 0.7 :fade-out 0.2)", 1),
        (
            "(Clip f 0 :until 0.2 :fade-out 0.1) (Clip i 0.15 :fade-in 0.7)",
            2,
        ),
        (
            "(Clip f 0 :fade-in 3.0) (Clip i 0 :fade-in 7.0) (Clip f 0 :until 0.3 :from 1 :fade-in 0.7 :fade-out 0.1)",
            1,
        ),
        ("(Clip f 0 :until 0.3) (Clip i 0)", 1),
        ("(Clip f 0.05 :until 0.1) (Clip i 0.15)", 0),
    ] {
        let text = format!(
            "{FILES}(Timeline t (Track v {clips}))\n(let [k (playhead t)] (texture t.v k)){SCRIPT}"
        );
        let program = Program {
            size: Size::Of(4, 2),
            ..Program::new(&text)
        };
        let without = ticks(&text);
        let (mut lays, mut refuses) = (StepByStep::default(), Refuses::default());
        let devices: [&mut dyn Device; 2] = [&mut lays, &mut refuses];
        for device in devices {
            let on = run_on(&program, &Recording::of_block(&text, TICKS), device);
            let Outcome::Values { ticks, .. } = on else {
                panic!("{text}: {on:?}");
            };
            assert_eq!(ticks, without, "{text}");
        }
        assert_eq!(lays.kernels.len(), refuses.asked, "{text}");
        let mut different: Vec<Kernel> = Vec::new();
        for kernel in lays.kernels {
            if !different.contains(&kernel) {
                different.push(kernel);
            }
        }
        assert_eq!(different.len(), kernels, "{text}");
    }
}

/// The voices of each tick, without the `audio` that gives each: name, time and factor.
fn voices(text: &str) -> Vec<Vec<(String, i128, u32)>> {
    let of = |effect: &Effect| match &effect.value {
        Value::Audio(voices) => voices
            .iter()
            .map(|voice| (voice.name.clone(), voice.time, voice.factor.to_bits()))
            .collect::<Vec<_>>(),
        other => panic!("{text}: {other:?}"),
    };
    ticks(text)
        .iter()
        .map(|tick| tick.effects.iter().flat_map(of).collect())
        .collect()
}

/// LINE-15, LINE-16, LINE-18, LINE-19, LINE-34: the sound of a track is the sum of its clips, each from its own time and as
/// loud as its blend says.
#[test]
fn the_sound_of_a_track_is_the_sum_of_its_clips() {
    let of = |sound: &str| {
        voices(&format!(
            "{FILES}(Timeline t (Track v (Clip s 0 :until 0.125 :fade-out 0.0625) (Clip f 0:00.0625 :from 0.5 :fade-in 0.125)))
             (let [k (playhead t) x (seconds k)] (output boxen {sound})){SCRIPT}"
        ))
    };
    let first = "(cond ((< x 0.0625) (audio s k)) ((< x 0.125) (* (/ (seconds (- (seconds 0.125) k)) 0.0625) (audio s k))) :else (silence))";
    let second = "(let [since (- k (seconds 0.0625)) sound (audio f (+ since (seconds 0.5)))]
        (cond ((< x 0.0625) (silence)) ((< x 0.1875) (* (/ (seconds since) 0.125) sound)) :else sound))";
    assert_eq!(of("(audio t.v k)"), of(&format!("(+ {first} {second})")));
}

/// LINE-40, LINE-43 to LINE-45, LINE-48: over clips that compute a track is what the `fn` of the clip that holds there
/// gives at the time of its source, the later one over the earlier, with a `lerp` in a blend, and what stands behind
/// `:else` where none holds.
#[test]
fn a_track_over_clips_that_compute_is_written_out() {
    let of = |form: &str| {
        ticks(&format!(
            "(Control w :default 0.75)
             (Timeline t (Track v (Clip (fn [x] (* (control w) (seconds x))) 0.03125 :from 0.5 :until 0.125)
               (Clip (fn [x] (sin (* 40.0 (seconds x)))) 0:00.0625 :until 0.1875 :fade-in 0.03125 :fade-out 0.0625)))
             (let [k (playhead t) at (seconds k) n (+ (prev n 0) 1) between (* 0.5 (float n))] {form})
             ;; @ 5 w 0.25"
        ))
    };
    let share = |from: &str| format!("(clamp {from} 0.0 1.0)");
    let share = format!(
        "(* {} {})",
        share("(/ (seconds (- k (seconds 0.0625))) 0.03125)"),
        share("(/ (seconds (- (seconds 0.1875) k)) 0.0625)")
    );
    let by_hand = format!(
        "(let [x (seconds (- k (seconds 0.0625)))
               below (if (and (>= at 0.03125) (< at 0.125)) (* (control w) (seconds (+ (- k (seconds 0.03125)) (seconds 0.5)))) between)]
           (if (and (>= at 0.0625) (< at 0.1875)) (lerp below (sin (* 40.0 x)) {share}) below))"
    );
    assert_eq!(of("(track t.v k :else between)"), of(&by_hand));
}

/// LINE-51, LINE-52: where all that a clip does is to play its source, it is that source.
#[test]
fn a_clip_that_plays_a_source_is_that_source() {
    let clips = |video: &str, sound: &str| {
        format!(
            "{FILES}(Timeline t (Track v (Clip {video} 0:00.03125 :from 0.5 :until 0.2 :fade-in 0.0625) (Clip i 0.15625 :until 0.21875 :fade-out 0.05))
               (Track a (Clip {sound} 0 :until 0.125 :fade-out 0.0625) (Clip f 0:00.0625 :from 0.5 :fade-in 0.125)))
             (let [k (playhead t)] FORM){SCRIPT}"
        )
    };
    let written = clips("f", "s");
    let computed = clips("(fn [x] (texture f x))", "(fn [x] (audio s x))");
    let picture = |text: &str| ticks(&text.replace("FORM", "(texture t.v k)"));
    assert_eq!(picture(&computed), picture(&written));
    let sound = |text: &str| voices(&text.replace("FORM", "(output boxen (audio t.a k))"));
    assert_eq!(sound(&computed), sound(&written));
}

/// LINE-54, LINE-55: what counts by its place in the text counts for each form that reads the track, and for each clip by
/// its number: neither where the lines stand nor a further clip behind it nor another reader changes it.
#[test]
fn a_clip_has_random_numbers_of_its_own() {
    let of = |clips: &str, forms: &str| {
        let text = format!("(Timeline t (Track v {clips}))\n(let [k (seconds 0.5)] {forms})");
        let values = ticks(&text).into_iter().map(|tick| tick.value);
        values.collect::<Vec<_>>()
    };
    let (clip, read) = (
        "(Clip (fn [x] (random)) 0 :until 1)",
        "(track t.v k :else 0.0)",
    );
    let one = of(clip, read);
    assert_eq!(of(&format!("\n\n  {clip}\n"), &format!("\n{read}")), one);
    assert_eq!(of(&format!("{clip} {clip}"), read).len(), one.len());
    assert_ne!(
        of(&format!("{clip} {clip}"), read),
        one,
        "the later one holds"
    );
    let later = clip.replace("0 :until 1", "1 :until 2");
    assert_eq!(of(&format!("{clip} {later}"), read), one);
    for tick in of(clip, &format!("[{read} {read}]")) {
        let Some(Value::List(both)) = tick else {
            panic!("{tick:?}");
        };
        assert_ne!(both[0], both[1]);
    }
}

/// LINE-41, LINE-42: the `fn` of a clip computes where the track is read, so that what it reads, another track among it, is
/// that of this island and this tick, and what it would lack where its clip does not hold is missing nowhere (FAIL-01).
#[test]
fn a_clip_computes_only_where_it_holds() {
    let of = |clip: &str| {
        ticks(&format!(
            "(Timeline u (Track a (Key 0 0.0) (Key 0.125 4.0 :ease :in)))
             (Timeline t (Track v (Clip (fn [x] {clip}) 0.0625 :until 0.125)))
             (let [k (playhead t)] (track t.v k :else -1.0))"
        ))
    };
    let guarded = "(if (< (seconds x) 0.0625) (track u.a (+ x (seconds 0.0625))) 0.0)";
    let bare = "(if (< (seconds x) 0.0625) (track u.a (+ x (seconds 0.0625))) (raise \"none\"))";
    assert_eq!(of(bare), of(guarded));
}

/// LINE-09, LINE-17: what a body on the GPU reads of a timeline is the same in all its texels, as if it stood outside.
#[test]
fn a_body_on_the_gpu_reads_as_if_from_outside() {
    let of = |outside: &str, inside: &str| {
        ticks(&format!(
            "{FILES}(defenum Weg (Hier) (Fern Float))
             (Timeline t (Track a (Key 0 1.0) (Key 0.1 4.0 :ease :in-out)) (Track e (Key 0 (Hier)) (Key 0.1 (Fern 2.0)))
               (Track v (Clip i 0:00.02) (Clip f 0.12)) (Loop 0.1 0.15))
             (let [k (playhead t) {outside}] (generate (rel 1.0) (fn [p] {inside}))){SCRIPT}"
        ))
    };
    for (read, body) in [
        ("(track t.a k)", "(* X p.uv.x)"),
        ("(track t.a (+ k k))", "(+ X (* X p.uv.y))"),
        (
            "(track t.e k)",
            "(match X ((Hier) p.uv.x) ((Fern y) (* y p.uv.y)))",
        ),
        (
            "(texture t.v k)",
            "(let [c (texel X (ivec2 0 0))] (+ c.g p.uv.x))",
        ),
    ] {
        let outside = of(&format!("x {read}"), &body.replace('X', "x"));
        assert_eq!(of("", &body.replace('X', read)), outside, "{read}");
    }
}

/// LINE-01, LINE-04 to LINE-06, LINE-20, LINE-25, LINE-29, LINE-39: however else a `Timeline` is written, it is wrong in
/// the same way, and what is wrong beside it is found all the same (FIND-09).
#[test]
fn a_timeline_is_written_in_one_way() {
    let codes = |text: &str| -> Vec<_> { findings(text).into_iter().map(|of| of.code).collect() };
    let one = codes("(Timeline t (Spur a))\n1");
    assert_eq!(one.len(), 1);
    for part in [
        "(Track a)",
        "(Track a 1.0)",
        "(Track a (Key x 1.0))",
        "(Track a (Key 0:5 1.0))",
        "(Track a (Key 0:60 1.0))",
        "(Track a (Key 0))",
        "(Track a (Key 0 1.0 2.0))",
        "(Track a (Key 0 1.0 :ease :sin))",
        "(Track a (Key 0 1.0 :until 2))",
        "(Track a (Key 1 1.0) (Key 0 1.0))",
        "(Track a (Key 0 1.0) (Clip s 1))",
        "(Track a (Clip s 0 :fade-out 1))",
        "(Track a (Clip s 0 :fade-in -1))",
        "(Loop 1 1)",
        "(Loop 1)",
        "(Loop 1 3) (Loop 2 4)",
        "(Marker m)",
        "(Marker 1 m)",
        "7",
    ] {
        let text = |rest: &str| format!("(Sound s :file \"a.wav\")\n(Timeline t {part})\n{rest}");
        assert_eq!(codes(&text("1")), one, "{part}");
        let beside = codes(&text("(+ 1 true)"));
        assert_eq!(beside.len(), 2, "{part} {beside:?}");
    }
}

/// DEFOP-08, LINE-32, LET-11: a program may call something of its own `track`, `playhead` or `marker`.
#[test]
fn a_binding_hides_a_word() {
    let ways = [
        "(let [NAME (fn [a b] (+ a b))] (NAME 1 2))",
        "(defop NAME [(a Int) (b Int)] -> Int (+ a b)) (NAME 1 2)",
        "(let [t 2 NAME t] (+ NAME 1))",
    ];
    for way in ways {
        let other = answer(&way.replace("NAME", "other"));
        for word in ["track", "playhead", "marker"] {
            assert_eq!(answer(&way.replace("NAME", word)), other, "{way} {word}");
        }
    }
}

/// LINE-05, LINE-09: a track with many Keys and a timeline with many tracks end no run, and each Key counts.
#[test]
fn many_keys_and_tracks_go_on() {
    let keys: String = (0..2000).map(|k| format!("(Key {k} {k}.0) ")).collect();
    let line = "(for-each [n (range 40)] (seconds (seconds (* 51.25 (float n)))))";
    let line = line.replace("(seconds (seconds", "(track t.a (seconds");
    assert_eq!(
        ticks(&format!("(Timeline t (Track a {keys}))\n{line}")),
        ticks(&format!(
            "(Timeline t (Track a (Key 0 0.0) (Key 1999 1999.0)))\n{line}"
        )),
    );
    let tracks: String = (0..400)
        .map(|k| format!("(Track a{k} (Key 0 {k})) (Marker m{k} {k}) (Loop {k} {k}.5)\n"))
        .collect();
    let sum: String = (0..400).map(|k| format!(" (track t.a{k} k)")).collect();
    assert_eq!(
        ticks(&format!(
            "(Timeline t {tracks})\n(let [k (playhead t)] [{sum}])"
        )),
        ticks("(range 400)"),
    );
}

/// LINE-09, FAIL-02: a Key that fails lacks only at the places that need it, for each element of a `for-each` by itself:
/// between the Key before it and the one behind it.
#[test]
fn a_key_that_fails_lacks_only_around_it() {
    let track = |k: usize, value: &str| {
        let keys = (0..4).map(|n| match n == k {
            true => format!("(Key 0:0{} {value})", 2 * n),
            false => format!("(Key 0:0{} {n}.5)", 2 * n),
        });
        format!(
            "(Timeline t (Track a {}))",
            keys.collect::<Vec<_>>().join(" ")
        )
    };
    for k in 0..4 {
        for fails in ["(raise \"x\")", "(first! (range 0))"] {
            let of = |track: &str, body: &str| {
                let places = "(for-each [n (range 48)] (let [x (- (* 0.25 (float n)) 1.0)] BODY))";
                ticks(&format!("{track}\n{}", places.replace("BODY", body)))
                    .remove(0)
                    .value
            };
            let caught = of(
                &track(
                    k,
                    &format!("(float {fails})").replace("(float (raise \"x\"))", fails),
                ),
                "(try (track t.a (seconds x)) :else -1.0)",
            );
            // Before the first Key there is only that one, and behind the last one only the last.
            let from = match k {
                0 => "true".to_string(),
                _ => format!("(>= x {}.0)", 2 * (k - 1)),
            };
            let until = match k {
                3 => "true".to_string(),
                _ => format!("(< x {}.0)", 2 * (k + 1)),
            };
            let by_hand = of(
                &track(k, "0.0"),
                &format!("(if (and {from} {until}) -1.0 (track t.a (seconds x)))"),
            );
            assert!(caught.is_some());
            assert_eq!(caught, by_hand, "{k} {fails}");
        }
    }
}
