//! What a kernel reads where it lies is not copied. Rasters between which each texel chooses have to lie in one buffer, and what
//! stands of them is copied there once, and not in every tick. What a program gives is not stated here (AGENTS.md rule 30): the
//! CPU gives the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::Gpu;
use gpus::gpus;

/// Rasters that stand, and one that is another one in each tick, each of a mebibyte for each of its numbers.
const BEGINS: &str = "(let [t (+ (prev t 0) 1) h (float t) even (= (mod t 2) 0)
    a (generate (pixels 512 512) (fn [p] (+ (float p.px.x) (* 3.0 (float p.px.y)))))
    b (generate (pixels 512 512) (fn [p] (- (* 5.0 (float p.px.x)) (float p.px.y))))
    c (generate (pixels 512 512) (fn [p] (* 0.5 (float (+ p.px.x p.px.y)))))
    v (generate (pixels 512 512) (fn [p] (vec3 (float p.px.x) (float p.px.y) 7.0)))
    m (generate (pixels 512 512) (fn [p] (+ h (float p.px.x))))
    n (* 2.0 m) f (fill (pixels 9 9) h)
    w (if even v.x v.y) d (if even a b) e (if even b a)
    i (generate (pixels 512 512) (fn [p] (rgba (* 0.1 h) p.uv.x p.uv.y 0.5)))
    j (generate (pixels 512 512) (fn [p] (rgba p.uv.y 0.25 p.uv.x 1.0)))]";

/// GPU-09: a kernel gives the same whether its rasters stand, some of them move, or they change places, and once the first
/// ticks are over, only those are copied that are other ones than before, whatever else other kernels read.
#[test]
fn what_stands_is_copied_once() {
    let reads = |rasters: &[&str]| {
        let (first, count) = (rasters[0], rasters.len());
        let reads = (0..count).map(|k| {
            format!(
                " (texel (or-else (at all (mod (+ {k} p.px.x) {count})) {first})
                    (ivec2 (* {0} p.px.x) (+ t (* {0} p.px.y))) :edge :wrap)",
                k + 7
            )
        });
        let reads: String = reads.collect();
        let all = rasters.join(" ");
        format!("(let [all [{all}]] (generate (pixels 16 8) (fn [p] (+ 0.25{reads}))))")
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
            "(let [all [v]] (generate (pixels 16 8) (fn [p]
                (let [q (texel (or-else (at all p.px.x) v) (* 9 p.px))] q.y))))"
                .to_string(),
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
        (all(&[&["a", "m"], &["a", "n"], &["c", "a"]]), 2),
        // Kernels one after the other, each over what the one before it gives.
        (
            "(fold m (range 5) (fn [r i] (let [all [r a]] (generate (pixels 512 512) (fn [p]
                (+ (texel (or-else (at all (mod p.px.x 2)) a) p.px)
                    (texel (or-else (at all (mod p.px.y 2)) a) p.px)))))))"
                .to_string(),
            5,
        ),
    ];
    for mut gpu in gpus() {
        for (body, moves) in &bodies {
            let text = format!("{BEGINS} {body})");
            let more = copied_in_the_end(&mut gpu, &text);
            assert_eq!(more, moves * 4 * 512 * 512, "{text}");
        }
    }
}

/// GPU-09: a raster of which one pass has given all is read where it lies, in every tick, whoever moves and whatever stands.
#[test]
fn what_one_pass_has_given_is_not_copied() {
    // How many rasters of a number each of the last ticks copies.
    let bodies = [
        ("(+ (* 0.5 m) (* n a))", 0),
        (
            "(generate (pixels 512 512) (fn [p] (+ (* 2.0 (texel m p.px)) (texel v p.px))))",
            0,
        ),
        // One of its numbers, and another one in each tick.
        (
            "(generate (pixels 16 8) (fn [p] (let [q (texel v (* 9 p.px))] (+ q.y (texel w p.px)))))",
            0,
        ),
        (
            "(let [s (* h v)] (generate (pixels 16 8) (fn [p] (let [q (sample s p.uv)] q.y))))",
            0,
        ),
        // A feedback, and one through a cell that looks at each number.
        (
            "(let [r (generate (pixels 512 512) (fn [p]
                (+ (* 0.5 (texel (prev r m) p.px)) (* 0.25 (texel a (ivec2 p.px.y p.px.x))))))] r)",
            0,
        ),
        (
            "(let [r (generate (pixels 512 512) (fn [p] (let [q (texel (prev r v) p.px)]
                (vec3 (* 0.5 q.y) (/ q.x (- q.z q.z)) (+ h q.z)))))] (generate (pixels 16 8) (fn [p]
                (let [q (texel r p.px)] (if (is-nan (+ q.x q.y)) h (+ q.x q.z))))))",
            0,
        ),
        // One effect after the other.
        (
            "(fold m (range 5) (fn [r i] (generate (pixels 512 512) (fn [p]
                (+ (* 0.5 (texel r p.px)) (texel a (ivec2 p.px.y (+ i p.px.x)) :edge :wrap))))))",
            0,
        ),
        // Of a colour one channel, two of which none shares its words with the other, and all but one.
        (
            "(generate (pixels 16 8) (fn [p] (let [q (texel i (* 9 p.px))] q.g)))",
            0,
        ),
        (
            "(generate (pixels 16 8) (fn [p] (let [q (texel i (* 9 p.px))] (- q.r q.a))))",
            0,
        ),
        (
            "(generate (pixels 512 512) (fn [p] (let [q (texel i p.px) r (texel j p.px)]
                (rgba (* q.r r.b) (* q.g r.g) (* q.b r.r) 1.0))))",
            0,
        ),
        // Each texel chooses between two colours, of which one stands: the other one has two words for its four numbers.
        (
            "(let [all [i j]] (generate (pixels 16 8) (fn [p]
                (let [q (texel (or-else (at all (mod p.px.x 2)) i) p.px)] (+ q.r q.g q.b q.a)))))",
            2,
        ),
        // Each texel chooses between two of them, and reads one where it lies, too.
        (
            "(let [all [a m]] (generate (pixels 16 8) (fn [p]
                (+ (texel m p.px) (texel (or-else (at all (mod p.px.x 2)) a) p.px)))))",
            1,
        ),
    ];
    for mut gpu in gpus() {
        for (body, moves) in &bodies {
            let text = format!("{BEGINS} {body})");
            assert_eq!(
                copied_in_the_end(&mut gpu, &text),
                moves * 4 * 512 * 512,
                "{text}"
            );
        }
    }
}

/// How many bytes a tick copies after the first ones.
fn copied_in_the_end(gpu: &mut Gpu, text: &str) -> u64 {
    let program = Program {
        text,
        size: Size::Of(7, 5),
    };
    let mut copied = |ticks: usize| {
        let begun = gpu.copied();
        let recording = Recording::ticks(ticks);
        let with = run_on(&program, &recording, gpu);
        assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
        let without = run(&program, &recording);
        assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
        gpu.copied() - begun
    };
    let more = copied(15) - copied(12);
    assert_eq!(more % 3, 0, "{text}");
    more / 3
}
