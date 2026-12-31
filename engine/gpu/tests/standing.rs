//! What a kernel reads and what stands is copied into its buffer once, and not in every tick. What a program gives is not
//! stated here (AGENTS.md rule 30): the CPU gives the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use gpus::gpus;

/// Rasters that stand, and one that is another one in each tick, each of a mebibyte for each of its numbers.
const BEGINS: &str = "(let [t (+ (prev t 0) 1) h (float t) even (= (mod t 2) 0)
    a (generate (pixels 512 512) (fn [p] (+ (float p.px.x) (* 3.0 (float p.px.y)))))
    b (generate (pixels 512 512) (fn [p] (- (* 5.0 (float p.px.x)) (float p.px.y))))
    c (generate (pixels 512 512) (fn [p] (* 0.5 (float (+ p.px.x p.px.y)))))
    v (generate (pixels 512 512) (fn [p] (vec3 (float p.px.x) (float p.px.y) 7.0)))
    m (generate (pixels 512 512) (fn [p] (+ h (float p.px.x))))
    n (* 2.0 m) f (fill (pixels 9 9) h)
    w (if even v.x v.y) d (if even a b) e (if even b a)]";

/// GPU-09: a kernel gives the same whether its rasters stand, some of them move, or they change places, and once the first
/// ticks are over, only those are copied that are other ones than before, whatever else other kernels read.
#[test]
fn what_stands_is_copied_once() {
    let reads = |rasters: &[&str]| {
        let reads = rasters.iter().enumerate().map(|(k, raster)| {
            format!(
                " (texel {raster} (ivec2 (* {0} p.px.x) (+ t (* {0} p.px.y))) :edge :wrap)",
                k + 7
            )
        });
        let reads: String = reads.collect();
        format!("(generate (pixels 16 8) (fn [p] (+ 0.25{reads})))")
    };
    let all = |kernels: &[&[&str]]| {
        let kernels: String = kernels.iter().map(|rasters| reads(rasters)).collect();
        format!("[{kernels}]")
    };
    // How many of them each of the last ticks copies.
    let bodies = [
        (reads(&["a", "b", "c"]), 0),
        (reads(&["a", "m", "c"]), 1),
        (reads(&["m", "b"]), 1),
        // One of its three numbers is read.
        (
            "(generate (pixels 16 8) (fn [p] (let [q (texel v (* 9 p.px))] q.y)))".to_string(),
            0,
        ),
        // Less than half of it stands.
        (reads(&["m", "b", "(prev m m)"]), 3),
        // The same two in turn, for each of which a buffer stands, whether the body asks for the turn or not.
        (reads(&["(if even a b)", "(if even b a)"]), 0),
        (reads(&["d", "e"]), 0),
        // Two kernels that read the same, and one that reads something else as large.
        (
            format!(
                "[{} {} {}]",
                reads(&["a", "b"]),
                reads(&["a", "b"]).replace("0.25", "0.5"),
                reads(&["b", "c"])
            ),
            0,
        ),
        // Of these the kernel knows only two at a time.
        (reads(&["a", "(if (< (mod t 8) 4) b c)"]), 0),
        // Another one of its numbers in each tick, from the same buffer.
        (reads(&["w"]), 0),
        // Beside what the CPU sends.
        (reads(&["a", "f", "b"]), 0),
        (reads(&["f", "a", "m", "c"]), 1),
        // Kernels that read one of them in common, with others that stand and that move.
        (all(&[&["a", "b"], &["a", "c"]]), 0),
        (all(&[&["b", "a"], &["b", "c"], &["b", "v.x"]]), 0),
        (all(&[&["a", "b"], &["a", "m"]]), 1),
        (all(&[&["a", "m"], &["a", "b"]]), 1),
        // What makes `n` reads `m`, too.
        (all(&[&["a", "m"], &["a", "n"], &["c", "a"]]), 3),
        // Kernels one after the other, each over what the one before it gives.
        (
            "(fold m (range 5) (fn [r i] (generate (pixels 512 512) (fn [p]
                (+ (* 0.5 (texel r p.px)) (texel a (ivec2 p.px.y (+ i p.px.x)) :edge :wrap))))))"
                .to_string(),
            5,
        ),
    ];
    for mut gpu in gpus() {
        for (body, moves) in &bodies {
            let text = format!("{BEGINS} {body})");
            let program = Program {
                text: &text,
                size: Size::Of(7, 5),
            };
            let mut copied = |ticks: usize| {
                let begun = gpu.copied();
                let recording = Recording::ticks(ticks);
                let with = run_on(&program, &recording, &mut gpu);
                assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
                let without = run(&program, &recording);
                assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
                gpu.copied() - begun
            };
            let more = copied(15) - copied(12);
            assert_eq!(more, 3 * moves * 4 * 512 * 512, "{text}");
        }
    }
}
