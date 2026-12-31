//! What a `prev` in a GPU body reads after a swap that changes the size of a raster in its cell (SWAP-64): the same as one
//! outside the body, on the CPU and on a device. What a program gives is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;

use device::StepByStep;
use fugator::{Outcome, Program, Recording, Size, run, run_on};

const TICKS: usize = 7;

const HEAD: &str = "(defrecord F (bild (Texture Color)) (n Int))\n";

fn shown(outcome: &Outcome) -> String {
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    format!("{outcome:?}")
}

/// The outcomes without a device and with one.
fn both(text: &str) -> [Outcome; 2] {
    let program = Program {
        size: Size::Of(3, 2),
        ..Program::new(text)
    };
    let recording = Recording::of_block(text, TICKS);
    let with = run_on(&program, &recording, &mut StepByStep::default());
    [run(&program, &recording), with]
}

/// What it gives without a device, and the same with one.
fn given(text: &str) -> String {
    let [without, with] = both(text).map(|outcome| shown(&outcome));
    assert_eq!(with, without, "{text}");
    without
}

/// Without a device and with one it does not know how to go on.
fn stops(text: &str) {
    for outcome in both(text) {
        assert!(
            matches!(outcome, Outcome::Stop { .. }),
            "{outcome:?}, {text}"
        );
    }
}

/// The versions behind each other, each with the head.
fn swapped(versions: &[String]) -> String {
    let versions = versions.iter().map(|of| format!("{HEAD}{of}"));
    let mut text = String::new();
    for (k, version) in versions.enumerate() {
        if k > 0 {
            text += &format!("\n;; === swap {}\n", 3 * k);
        }
        text += &version;
    }
    text
}

/// SWAP-64, RASTER-58, RASTER-71, RASTER-72: a body reads the raster of its cell in the size of the start value, whatever
/// stands behind `:resize`, also where that is known only in the tick or the start value is one of two.
#[test]
fn a_body_reads_its_cell_in_the_new_size() {
    let kinds = [
        (
            "(* 0.3 (float (+ p.px.x (* 5 p.px.y))))",
            "(+ 0.25 (* 0.5 q))",
        ),
        ("(+ p.px.x (* 7 p.px.y))", "(+ q 1)"),
        ("(> p.px.x p.px.y)", "(not q)"),
        (
            "(rgba p.uv.x p.uv.y 0.3 0.5)",
            "(rgba (* 0.5 q.r) q.b q.g 0.75)",
        ),
        ("(vec3 p.uv.x 3.5 p.uv.y)", "(vec3 q.y (* 0.5 q.x) q.z)"),
    ];
    let resizes = [
        "",
        ":resize :nearest",
        ":resize :reset",
        ":resize art",
        ":resize (if spaet :reset :nearest)",
    ];
    // Which size an `if` has, the text does not show, so only the last version may have one.
    let starts = ["r", "(if spaet r s)"];
    for (begins, next) in kinds {
        for resize in resizes {
            for start in starts {
                let version = |k: usize, size: &str, reads: &str| {
                    let start = if k == 2 { start } else { "r" };
                    let prev = format!("(prev w {start} {resize})");
                    let (outside, inside) = match reads {
                        "in the body" => (String::new(), prev),
                        _ => (format!("v {prev}"), "v".into()),
                    };
                    format!(
                        "(let [t (+ (prev t 0) 1) spaet (> t 4) art (if (= (mod t 2) 0) :reset :nearest)
                               r (generate {size} (fn [p] {begins}))
                               s (generate {size} (fn [p] (let [q {begins}] {next}))) {outside}
                               w (generate {size} (fn [p] (let [q (texel {inside} p.px)] {next})))]
                           w)"
                    )
                };
                let sizes = ["(pixels 3 2)", "(pixels 5 4)", "(rel 0.5)"];
                let [inside, outside] = ["in the body", "outside"]
                    .map(|reads| swapped(&[0, 1, 2].map(|k| version(k, sizes[k], reads))));
                assert_eq!(given(&inside), given(&outside), "{inside}");
            }
        }
    }
}

/// The same where a record holds the raster and a `prev` reads its field. One that reads the whole record stops with a device
/// where it does without one, and reads it where all sizes stay.
#[test]
fn a_body_reads_the_raster_of_a_record_in_the_new_size() {
    let version = |size: &str, [outside, inside]: [&str; 2]| {
        format!(
            "(let [t (+ (prev t 0) 1) r (generate {size} (fn [p] (rgba p.uv.x p.uv.y 0.3 0.5))) {outside}
                   w (F :bild (generate {size} (fn [p] (let [q (sample {inside} p.uv)] (rgba (* 0.5 q.r) q.b q.g 0.75)))) :n t)]
               w.bild)"
        )
    };
    let sizes = ["(pixels 3 2)", "(pixels 5 4)", "(pixels 2 7)"];
    for resize in ["", ":resize :nearest", ":resize :reset"] {
        let prev = format!("(prev w.bild r {resize})");
        let outside = format!("v {prev}");
        let [inside, outside] = [["", &*prev], [&*outside, "v"]]
            .map(|reads| swapped(&sizes.map(|size| version(size, reads))));
        assert_eq!(given(&inside), given(&outside), "{inside}");
    }
    // Whether a record loses something the text does not show, so a word lets the swap come.
    let whole = ["", "(let [v (prev w (F :bild r :n 0))] v.bild)"];
    let confirmed = |sizes: [&str; 2]| {
        let text = swapped(&sizes.map(|size| version(size, whole)));
        text.replace("=== swap 3", "=== swap 3 confirm")
    };
    given(&confirmed(["(pixels 3 2)", "(pixels (+ 1 2) 2)"]));
    stops(&confirmed(["(pixels 3 2)", "(pixels 5 4)"]));
}

/// Two in one body read the same cell in two ways.
#[test]
fn one_body_reads_a_cell_in_two_ways() {
    let version = |size: &str, [outside, a, b]: [&str; 3]| {
        format!(
            "(let [r (generate {size} (fn [p] (* 0.3 (float (+ p.px.x (* 5 p.px.y)))))) {outside}
                   w (generate {size} (fn [p] (+ (texel {a} p.px) (* 0.5 (texel {b} p.px)))))]
               w)"
        )
    };
    let ways = [
        "(prev w r)",
        "(prev w r :resize :nearest)",
        "(prev w r :resize :reset)",
    ];
    for a in ways {
        for b in ways {
            let outside = format!("a {a} b {b}");
            let [inside, outside] = [["", a, b], [&*outside, "a", "b"]].map(|reads| {
                swapped(&["(pixels 3 2)", "(pixels 5 4)"].map(|size| version(size, reads)))
            });
            assert_eq!(given(&inside), given(&outside), "{inside}");
        }
    }
}

/// FINITE-13, FINITE-14: a part that was never finite in the cell is that of the start value also in the new size, and
/// zero where that has none, also where `:resize :reset` takes the start value and the cell was finite.
#[test]
fn a_part_that_was_never_finite_is_that_of_the_start_value() {
    let first = |x: &str| {
        format!(
            "(let [r (fill (pixels 3 2) 0.25)
                   w (generate (pixels 3 2) (fn [p] (if (= p.px.x 0) {x} (+ 0.5 (texel (prev w r) p.px)))))]
               w)"
        )
    };
    for first in [first("(/ 1.0 0.0)"), first("7.0")] {
        for begins in ["(+ 3.0 p.uv.x)", "(/ (float (- p.px.x 1)) 0.0)"] {
            let mut all: Vec<[String; 2]> =
                ["", ":resize :nearest", ":resize :reset", ":resize art"]
                    .map(|resize| {
                        let prev = format!("(prev w r {resize})");
                        [format!("v {prev}"), format!("(texel {prev} p.px)")]
                    })
                    .into();
            // Each texel chooses.
            all.push([
                "u (prev w r :resize :nearest) v (prev w r :resize :reset)".into(),
                "(texel (prev w r :resize (if (< p.px.x 2) :nearest :reset)) p.px)".into(),
            ]);
            for (k, [before, inside]) in all.iter().enumerate() {
                for size in ["(pixels 5 4)", "(pixels 1 1)", "(rel 1.0)"] {
                    let version = |[outside, inside]: [&str; 2]| {
                        format!(
                            "(let [t (+ (prev t 0) 1) art (if (= (mod t 2) 0) :reset :nearest)
                                   r (generate {size} (fn [p] {begins})) {outside}
                                   w (generate {size} (fn [p] (+ 0.5 {inside})))]
                               w)"
                        )
                    };
                    let behind = match k {
                        4 => "(if (< p.px.x 2) (texel u p.px) (texel v p.px))",
                        _ => "(texel v p.px)",
                    };
                    let [inside, outside] = [["", inside], [before, behind]]
                        .map(|reads| swapped(&[first.clone(), version(reads)]));
                    assert_eq!(given(&inside), given(&outside), "{inside}");
                }
            }
        }
    }
}

/// A cell behind `:resize` runs in every tick, not only where a raster is converted (SWAP-64, INCR-01): from the tick after
/// the swap on it is as if another word stood there from the beginning.
#[test]
fn a_cell_behind_resize_runs_in_every_tick() {
    let version = |size: &str, how: &str| {
        format!(
            "(let [xs (pool Int :capacity 3 :init (fn [i] i) :domain :gpu) r (fill {size} 0.25)
                   w (generate {size} (fn [p] (+ (float p.px.x) (texel (prev w r) p.px))))
                   n (for-each [x xs] (texel (prev w r :resize {how}) (ivec2 x 0)))]
               n)"
        )
    };
    let counts =
        |most: usize| format!("(let [k (+ (prev k 0) 1)] (if (> k {most}) :reset :nearest))");
    let of = |how: &str| {
        given(&swapped(
            &["(pixels 4 1)", "(pixels 2 1)"].map(|size| version(size, how)),
        ))
    };
    // The swap comes in the fourth tick.
    assert_eq!(of(&counts(3)), of(":reset"));
    assert_eq!(of(&counts(4)), of(":nearest"));
    assert_ne!(of(":reset"), of(":nearest"));
}

/// Each texel may say itself how its raster is read: it is as if all were read in both ways.
#[test]
fn a_texel_says_how_it_reads_the_new_size() {
    let version = |size: &str, is_inside: bool| {
        let (outside, inside) = match is_inside {
            true => (
                "",
                "(texel (prev w r :resize (if (< p.px.x 2) :nearest :reset)) p.px)",
            ),
            false => (
                "a (prev w r :resize :nearest) b (prev w r :resize :reset)",
                "(if (< p.px.x 2) (texel a p.px) (texel b p.px))",
            ),
        };
        format!(
            "(let [r (generate {size} (fn [p] (* 0.3 (float (+ p.px.x (* 5 p.px.y)))))) {outside}
                   w (generate {size} (fn [p] (+ 0.25 (* 0.5 {inside}))))]
               w)"
        )
    };
    let sizes = ["(pixels 3 2)", "(pixels 5 4)", "(pixels 4 1)"];
    let [inside, outside] = [true, false].map(|is| swapped(&sizes.map(|size| version(size, is))));
    assert_eq!(given(&inside), given(&outside), "{inside}");
}

/// SWAP-64 in three dimensions.
#[test]
fn a_body_reads_a_volume_in_the_new_size() {
    for resize in ["", ":resize :nearest", ":resize :reset"] {
        let version = |size: &str, [outside, inside]: [&str; 2]| {
            format!(
                "(let [r (generate {size} (fn [p] (+ p.uvw.x (* 0.5 p.uvw.y p.uvw.z)))) {outside}
                       w (generate {size} (fn [p] (+ 0.25 (* 0.5 (texel {inside} p.px)))))]
                   w)"
            )
        };
        let sizes = ["(vox 3 2 2)", "(vox 2 3 5)", "(vox 4 1 3)"];
        let prev = format!("(prev w r {resize})");
        let outside = format!("v {prev}");
        let [inside, outside] = [["", &*prev], [&*outside, "v"]]
            .map(|reads| swapped(&sizes.map(|size| version(size, reads))));
        assert_eq!(given(&inside), given(&outside), "{inside}");
    }
}

/// The two programs of #1325: where the text of the start value no longer shows its size, and where it has another one.
#[test]
fn a_body_reads_its_cell_after_any_swap() {
    let first = "(let [r0 (generate (pixels 40 30) (fn [p] (float p.px.x)))
                       r6 (generate (pixels 40 30) (fn [p] (texel (prev r6 r0) p.px)))] r6)";
    for size in ["(pixels 40 30)", "(pixels 50 40)"] {
        let second = format!(
            "(let [r2 (generate {size} (fn [p] 0.5))
                   r4 (+ r2 r2)
                   r6 (generate {size} (fn [p] (texel (prev r6 r4) p.px)))] r6)"
        );
        given(&swapped(&[first.into(), second]));
    }
}

/// SWAP-64: where the text did not show how large the start value was, nobody knows whether the swap gives it another size,
/// so no kernel may read the raster as it lies.
#[test]
fn a_size_that_no_text_showed_stops() {
    let version = |size: &str| {
        format!(
            "(let [r (generate {size} (fn [p] 0.5))
                   s (+ r r)
                   w (generate {size} (fn [p] (+ 0.5 (texel (prev w s) p.px))))]
               w)"
        )
    };
    stops(&swapped(&["(pixels 4 2)", "(pixels 5 4)"].map(version)));
    given(&swapped(
        &["(pixels 4 2)", "(rel 1.0)"].map(|size| version(size).replace("4 2", "3 2")),
    ));
}

/// SWAP-64: a raster that has another size than its start value keeps it where the swap gives the start value no other one.
#[test]
fn a_raster_keeps_a_size_of_its_own() {
    let version = |size: &str, [outside, inside]: [&str; 2]| {
        format!(
            "(let [r (generate {size} (fn [p] p.uv.x)) {outside}
                   w (generate (pixels 5 4) (fn [p] (+ 0.5 (* p.uv.y (texel {inside} p.px)))))]
               w)"
        )
    };
    for sizes in [
        ["(pixels 3 2)", "(rel 1.0)"],
        ["(pixels 3 2)", "(pixels 2 3)"],
    ] {
        let [inside, outside] = [["", "(prev w r)"], ["v (prev w r)", "v"]]
            .map(|reads| swapped(&sizes.map(|size| version(size, reads))));
        assert_eq!(given(&inside), given(&outside), "{inside}");
    }
}

/// Of two start values the one counts that is chosen (SWAP-64): in a tick for all texels, or for each texel by itself. The
/// other one may have another size, or one that nobody knows.
#[test]
fn the_start_value_that_is_chosen_says_the_size() {
    let version = |sizes: [&str; 2], [outside, inside]: [&str; 2]| {
        let [r, s] = sizes;
        format!(
            "(let [t (+ (prev t 0) 1)
                   r (generate {r} (fn [p] (rgba p.uv.x 0.5 0.25 1.0)))
                   s (generate {s} (fn [p] (rgba p.uv.y 0.0 0.75 1.0)))
                   {outside}
                   w (generate {r} (fn [p] (+ (rgba 0.25 0.0 0.0 0.0) (* 0.5 {inside}))))]
               w)"
        )
    };
    // Before the swap the text shows how large the start value is.
    let [before, after, one] = [
        ["(pixels 3 2)", "(pixels 3 2)"],
        ["(pixels 5 4)", "(pixels 2 6)"],
        // Only the first one gets another size.
        ["(pixels 5 4)", "(pixels 3 2)"],
    ];
    let starts = [
        // The same one for all texels, in the tick of the swap the first or the second.
        ("(if (< t 5) r s)", ""),
        ("(if (> t 4) r s)", ""),
        ("(if (< t 5) s r)", ":resize (if (< t 5) :nearest :reset)"),
        ("(if (< t 5) s r)", ":resize (if (> t 4) :nearest :reset)"),
    ];
    for (after, (start, resize)) in [after, one]
        .into_iter()
        .flat_map(|after| starts.map(|of| (after, of)))
    {
        let prev = format!("(prev w {start} {resize})");
        let inside = version(after, ["", &format!("(texel {prev} p.px)")]);
        let outside = version(after, [&format!("v {prev}"), "(texel v p.px)"]);
        let [inside, outside] = [inside, outside]
            .map(|after| swapped(&[version(before, ["", "(texel (prev w r) p.px)"]), after]));
        assert_eq!(given(&inside), given(&outside), "{inside}");
    }
    // Each texel says which one. Of two `prev` with two start values the checker says so (PREV-04).
    let ways = [
        ["", "(texel (prev w (if (< p.px.x 2) r s)) p.px)"],
        [
            "a (prev w r) b (prev w s)",
            "(texel (if (< p.px.x 2) a b) p.px)",
        ],
    ];
    let [inside, outside] = ways.map(|reads| {
        let before = version(before, ["", "(texel (prev w r) p.px)"]);
        let text = swapped(&[before, version(after, reads)]);
        given(&text);
        let [Outcome::Values { ticks, .. }, _] = both(&text) else {
            unreachable!("it gives values")
        };
        format!("{ticks:?}")
    });
    assert_eq!(inside, outside);
    // How large the start value was the text does not show; but the one that is chosen has the size of the raster.
    let unknown = [
        ["(pixels 4 2)", "(pixels 2 2)"],
        ["(pixels 4 2)", "(pixels 5 2)"],
    ];
    for chosen in ["(if (< t 99) r s)", "(if (> t 99) s r)"] {
        let inside = format!("(texel (prev w {chosen}) p.px)");
        given(&swapped(
            &unknown.map(|sizes| version(sizes, ["", &inside])),
        ));
    }
}

/// Where a body reads the raster only some ticks after the swap, and in each round of a loop.
#[test]
fn a_body_reads_its_cell_later_and_in_rounds() {
    let version = |size: &str, from: i32, reads: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) r (generate {size} (fn [p] (* 2.0 p.uv.y)))]
               (if (> t {from}) (let [w (generate {size} (fn [p] {reads}))] w) r))"
        )
    };
    let one = "(+ 1.0 (texel (prev w r) p.px))";
    let rounds = "(fold 0.5 (range 3) (fn [a k] (+ (* 0.5 a) (texel (prev w r) (ivec2 (+ p.px.x k) p.px.y)))))";
    for reads in [one, rounds] {
        for size in ["(pixels 5 4)", "(pixels 1 2)"] {
            for from in [0, 5] {
                let versions = [version("(pixels 3 2)", 0, one), version(size, from, reads)];
                given(&swapped(&versions));
            }
        }
    }
}
