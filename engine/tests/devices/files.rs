//! What a program reads from files (`87-files`), as a line says what stands there.

use fugator::play::{Incoming, New};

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
