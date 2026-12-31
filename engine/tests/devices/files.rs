//! What a program reads from files (`87-files`), as a line says what stands there.

use fugator::play::{Contents, Incoming, New};
use fugator::{Effect, Step, Value, Voice};

use super::{Rehearsed, changing, played, rehearsed, same};

fn line(of: &str) -> Incoming {
    Incoming::Line(of.to_string())
}

fn version(text: &str) -> New {
    New {
        text: text.to_string(),
        confirm: false,
    }
}

/// Everything that a program reads of its sources, with more on top of the options of each.
fn reads(more: &str) -> String {
    let light = |of: &str| {
        format!(
            "(sum (let [b {of}] (generate (size-of b) (fn [p] (let [c (texel b p.px)] (+ c.r c.a))))))"
        )
    };
    let size = format!(":size :original {more}");
    let other = ":else (fill (pixels 1 1) (rgb 0.5 0.5 0.5))";
    format!(
        "(defrecord Read (bild (GpuValue Float)) (reihe (GpuValue Float)) (film (GpuValue Float)) (text Int) (zahl Int) (lang Duration)\n  \
           (aus Bool) (da Bool) (gut Bool) (alt Duration))\n\
         (Image bild :file \"b.png\" {size})\n(Images reihe :folder \"r\" {size})\n\
         (Video film :file \"f.mp4\" :loop true {size})\n(Sound gong :file \"g.wav\" {more})\n\
         (File text :file \"t.txt\" :type String :else \"leer\" {more})\n\
         (let [t (+ (prev t (seconds 0.0)) tick-dt)]\n  \
           (Read :bild {}\n    :reihe {}\n    :film {}\n    \
             :text (hash (file text)) :zahl (count reihe) :lang (duration film)\n    \
             :aus (ended? gong t) :da (ready? bild) :gut (ok? film) :alt (age reihe)))",
        light(&format!("(texture bild {other})")),
        light(&format!("(texture reihe 1 {other})")),
        light(&format!("(texture film t {other})")),
    )
}

/// What comes in at the sources of [`reads`], some of it a second time.
const CONTENTS: [(u64, &str); 9] = [
    (0, "bild (Image :size 3 2)"),
    (0, "film (Video :fps 25 :duration 0.2 :size 2 1)"),
    (1, "reihe (Images :size 1 1 :names \"b.png\" \"a.png\")"),
    (2, "gong (Sound :duration 0.05)"),
    (3, "text \"eins\""),
    (6, "text :unreadable"),
    (7, "film :gone"),
    (9, "film (Video :fps 50 :duration 0.1 :size 1 2)"),
    (10, "reihe (Images :size 2 2 :names \"c.png\")"),
];

fn contents() -> Vec<(u64, Incoming)> {
    CONTENTS.map(|(k, of)| (k, line(of))).to_vec()
}

/// ZS-10, FILE-65: what comes in from a file lies in the recording, and a rehearsal of it gives the same.
#[test]
fn a_recording_holds_what_came_in_from_a_file() {
    let of = reads(":watch true");
    let host = played(&of, 9, contents());
    assert!(host.refused.is_empty(), "{:?}", host.refused);
    assert!(same(&host.ticks, &rehearsed(&of, &host)));
}

/// FILE-66: what was read once is not read again with `:watch false`; the program goes on with what it has.
#[test]
fn what_is_read_once_takes_no_second_content() {
    let of = reads(":watch false");
    let host = played(&of, 9, contents());
    let again = ["film", "reihe"];
    let refused: Vec<&str> = host.refused.iter().map(|of| of.0.as_str()).collect();
    assert!(
        again
            .iter()
            .all(|name| refused.iter().any(|of| of.starts_with(name))),
        "{refused:?}"
    );
    assert!(same(&host.ticks, &rehearsed(&of, &host)));
}

/// FILE-61, TRACK-02: a file can hold persons as a tracker sees them, also in a record of the program, and what is read
/// of it is what a line says.
#[test]
fn persons_can_stand_in_a_file() {
    let person = r#"{"id": 3, "pos": [0, 0, 2], "head": [0, 1.5, 2], "hand-left": [-0.25, 1, 2], "hand_right": [0.25, 1, 2]}"#;
    let body = "(Body :id 3 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 1.5 2.0) :hand-left (vec3 -0.25 1.0 2.0) \
        :hand-right (vec3 0.25 1.0 2.0))";
    let nobody = body.replace(":id 3", ":id 0");
    for (of, otherwise, written, said) in [
        (
            "Body",
            nobody.as_str(),
            person.to_string(),
            body.to_string(),
        ),
        (
            "(List Body)",
            "(list Body)",
            format!("[{person}, {person}]"),
            format!("[{body} {body}]"),
        ),
        (
            "Probe",
            &format!("(Probe :wer {nobody} :takt 0)"),
            format!("{{\"takt\": 4, \"wer\": {person}}}"),
            format!("(Probe :wer {body} :takt 4)"),
        ),
    ] {
        let text = format!(
            "(defrecord Probe (wer Body) (takt Int))\n\
             (File x :file \"a.json\" :type {of} :else {otherwise} :watch true)\n(file x)"
        );
        let contents = Contents {
            bytes: Ok(written.into_bytes()),
            before: None,
            is_whole: true,
        };
        let read = played(
            &text,
            4,
            vec![(2, Incoming::File("x".to_string(), contents))],
        );
        let told = played(&text, 4, vec![(2, line(&format!("x {said}")))]);
        assert_eq!([&read.refused, &told.refused], [&[][..], &[]]);
        assert_ne!(read.ticks.first(), read.ticks.last());
        assert!(same(&read.ticks, &told.ticks), "{of}");
        assert!(same(&read.ticks, &rehearsed(&text, &read)), "{of}");
    }
}

/// Plays a program that becomes another one after three ticks.
fn becomes(first: &str, then: &str) -> Rehearsed {
    changing(first, 9, contents(), vec![(3, version(then))])
}

/// DEVICE-53, DEVICE-54: a source whose path means the same goes on over a swap with what it has read.
#[test]
fn a_source_goes_on_in_another_version() {
    let first = reads(":watch true");
    let without = played(&first, 9, contents());
    let then = first
        .replace("\"r\"", "\"./r/\"")
        .replace("\"f.mp4\"", "\"./f.mp4\"");
    assert_ne!(first, then);
    assert!(same(&becomes(&first, &then).ticks, &without.ticks));
}

/// DEVICE-53: a source with another path is a new one, which has read nothing yet.
#[test]
fn a_source_of_another_file_begins_anew() {
    let of = |path: &str| {
        format!("(File text :file \"{path}\" :type String :else \"leer\" :watch true)\n(file text)")
    };
    let host = becomes(&of("t.txt"), &of("u.txt"));
    let alone = played(&of("u.txt"), 1, Vec::new());
    assert!(same(&host.ticks[3..4], &alone.ticks));
    assert!(!same(&host.ticks[2..3], &alone.ticks));
}

/// FILE-17, SWAP-12: the time since the last event goes on over a swap, of a sound as of a picture.
#[test]
fn the_time_since_an_event_goes_on_in_another_version() {
    let text = |none: i32| {
        format!(
            "(Trigger los)\n(AudioOut boxen)\n(Sound gong :file \"g.wav\")\n\
             (Video film :file \"f.mp4\" :size :original)\n(output boxen (audio gong :on (port show los)))\n\
             (let [b (texture film :on (port show los))]\n  \
               (sum (generate (size-of b) (fn [p] (let [c (texel b p.px)] (+ c.r (float {none})))))))"
        )
    };
    let incoming = || {
        let of = [
            (0, "gong (Sound :duration 1.0)"),
            (0, "film (Video :fps 60 :duration 1.0 :size 2 1)"),
            (1, "los"),
            (13, "los"),
        ];
        of.map(|(k, of)| (k, line(of))).to_vec()
    };
    let without = played(&text(0), 9, incoming());
    let host = changing(
        &text(0),
        9,
        incoming(),
        vec![(4, version(&text(0).replace("(float 0)", "(float (* 2 0))")))],
    );
    let heard = |of: &Rehearsed| -> Vec<Vec<(String, i128)>> {
        let voices = of.ticks.iter().map(|tick| voices(&tick.effects));
        let time = |of: Vec<Voice>| of.into_iter().map(|of| (of.name, of.time)).collect();
        voices.map(time).collect()
    };
    assert_eq!(heard(&host), heard(&without));
    assert!(heard(&host).iter().filter(|of| !of.is_empty()).count() > 4);
    let values = |of: &Rehearsed| -> Vec<String> {
        let values = of.ticks.iter().map(|tick| format!("{:?}", tick.value));
        values.collect()
    };
    assert_eq!(values(&host), values(&without));
}

/// The voices that these effects give to a device.
fn voices(effects: &[Effect]) -> Vec<Voice> {
    let voices = effects.iter().filter_map(|effect| match &effect.value {
        Value::Audio(voices) => Some(voices.clone()),
        _ => None,
    });
    voices.flatten().collect()
}

/// FILE-12, EACH-12: the voice of an element goes with it where it moves in its list.
#[test]
fn a_voice_goes_with_its_element() {
    let text = "(Sound gong :file \"g.wav\")\n(AudioOut boxen)\n(let [n (+ (prev n 0) 1)]\n  \
                (for-each [x (if (< n 3) [1 2 2] [2 1 3 2]) :key x] (output boxen (* x (audio gong)))))";
    let host = played(text, 4, vec![(0, line("gong (Sound :duration 1.0)"))]);
    let ways = |k: usize| -> Vec<(f32, Vec<Step>)> {
        let voices = voices(&host.ticks[k].effects).into_iter();
        voices.map(|of| (of.factor, of.call)).collect()
    };
    let [before, after] = [1, 2].map(ways);
    assert_eq!(before.len(), 3);
    assert_eq!(after.len(), 4);
    for (factor, way) in &before {
        assert!(after.iter().any(|(of, there)| of == factor && there == way));
    }
    for (k, (_, way)) in after.iter().enumerate() {
        assert!(!after[..k].iter().any(|(_, there)| there == way));
    }
}

/// FILE-96: so does one that a function gives which stands outside of the `for-each`, also where that has a list of its own.
#[test]
fn a_voice_of_a_function_goes_with_its_element() {
    for functions in [
        "f (fn [y] (* y (audio gong)))",
        "g (fn [y] (* y (audio gong))) f (fn [y] (+ (g y) (g (* 8.0 y))))",
        "f (fn [y] (fold (silence) (for-each [z [1 8]] (* (* y (float z)) (audio gong))) (fn [a b] (+ a b))))",
        "g (fn [y] (* y (audio gong))) \
         f (fn [y] (fold (silence) (for-each [z [1 8]] (g (* y (float z)))) (fn [a b] (+ a b))))",
    ] {
        let text = format!(
            "(Sound gong :file \"g.wav\")\n(AudioOut boxen)\n(let [n (+ (prev n 0) 1) {functions}]\n  \
             (for-each [x (if (< n 3) [1 2] [4 2 1]) :key x] (output boxen (f (float x)))))"
        );
        let host = played(&text, 4, vec![(0, line("gong (Sound :duration 1.0)"))]);
        let ways = |k: usize| {
            let voices = voices(&host.ticks[k].effects).into_iter();
            voices.map(|of| (of.factor, of.call)).collect::<Vec<_>>()
        };
        let [before, after] = [1, 2].map(ways);
        assert_eq!(3 * before.len(), 2 * after.len(), "{text}");
        for voice in &before {
            assert!(after.contains(voice), "{text}");
        }
        // What a function gives twice in one element has the same way twice, but none has that of another element.
        let element = |factor: f32| if factor < 8.0 { factor } else { factor / 8.0 };
        for (factor, way) in &after {
            let mut same = after.iter().filter(|(_, there)| there == way);
            assert!(
                same.all(|(of, _)| element(*of) == element(*factor)),
                "{text}"
            );
        }
    }
}

/// FILE-96: a function that is called twice gives the same `audio` twice, and an operator one for each call.
#[test]
fn a_function_gives_the_same_audio_in_each_call() {
    let ways = |text: &str| {
        let text = format!("(Sound gong :file \"g.wav\")\n(AudioOut boxen)\n{text}");
        let host = played(&text, 1, vec![(0, line("gong (Sound :duration 1.0)"))]);
        let voices = voices(&host.ticks[0].effects);
        let [one, other] = &voices[..] else {
            panic!("{voices:?}")
        };
        (one.call.clone(), other.call.clone())
    };
    let (one, other) =
        ways("(let [f (fn [x] (* x (audio gong)))] (output boxen (+ (f 1.0) (f 0.5))))");
    assert_eq!(one, other);
    let (one, other) = ways(
        "(defop f [(x Float)] -> Audio (* x (audio gong)))\n(output boxen (+ (f 1.0) (f 0.5)))",
    );
    assert_ne!(one, other);
}
