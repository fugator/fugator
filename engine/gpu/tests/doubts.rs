//! Drawings of which the CPU does not ask at once whether the GPU could draw them: it hears that when it waits anyway, and where
//! one could not be drawn there the tick begins again. What a program gives is not stated here (AGENTS.md rule 30), only that it is
//! the same as on the CPU.

#[path = "shared/asks.rs"]
mod asks;
#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use gpus::gpus;

const TYPES: &str = "
    (defrecord V (pos Vec2) (color Color))
    (defrecord S (curve (Curve Vec2)) (width Float) (color Color))
    (defrecord W (at Vec2) (k Int))";

/// So many drawings, each moving, beside each other or each onto the one before.
fn many(count: usize, is_a_chain: bool) -> String {
    let draws = (0..count).map(|k| {
        let into = match k {
            1.. if is_a_chain => format!(":into d{}", k - 1),
            _ => String::new(),
        };
        let draw = match k % 3 {
            0 => "(draw m",
            1 => "(draw-strokes s",
            _ => "(text \"ab\" :size (+ 0.5 (* 0.01 h))",
        };
        format!("d{k} {draw} {into})\n")
    });
    let draws: String = draws.collect();
    let all = match is_a_chain {
        true => format!("d{}", count - 1),
        false => (1..count).fold("d0".to_string(), |sum, k| format!("(+ {sum} d{k})")),
    };
    format!(
        "{TYPES}
         (let [t (+ (prev t 0) 1) h (* 0.015625 (float t))
               m (mesh [(V :pos (vec2 h -0.75) :color (rgba 0.0 h 0.5 0.5)) (V :pos (vec2 0.9 -0.75) :color (rgba 0.0 0.2 0.5 0.5))
                        (V :pos (vec2 0.0 0.9) :color (rgba 0.0 0.2 h 0.5))])
               s [(S :curve (curve [(vec2 -0.5 h) (vec2 -0.5 0.5) (vec2 0.5 0.5) (vec2 0.5 h)]) :width 0.1 :color (rgb h 0.5 0.25))]
               {draws}]
           {all})"
    )
}

/// The same triangle for each texel of a raster on the GPU, which has in some ticks fewer of them, and here and there one more.
const OF_A_RASTER: &str = "
    (let [t (+ (prev t 0) 1) h (* 0.015625 (float t))
          at (generate (pixels 16 4) (fn [p] (W :at (vec2 (- (* 0.125 (float p.px.x)) 1.0) (+ h (* 0.25 (float p.px.y)))) :k p.px.x)))
          m (mesh [(V :pos (vec2 0.0 0.0) :color (rgb 0.5 0.25 1.0)) (V :pos (vec2 0.125 0.0) :color (rgb 0.5 0.25 1.0))
                   (V :pos (vec2 0.0 0.125) :color (rgb 0.5 0.25 1.0))])
          a (draw m :instances at :vertex (fn [v i] (with v :pos (+ v.pos i.at))))
          b (draw m :instances at :vertex (fn [v i] (with v :pos (+ (* 0.5 v.pos) i.at))) :into (* 0.5 a))]
      b)";

/// A tick waits once for all of its drawings, whether they stand beside each other or each goes onto the one before.
#[test]
fn drawings_let_nobody_wait() {
    let shows = [
        many(1, false),
        many(9, false),
        many(9, true),
        format!("{TYPES} {OF_A_RASTER}"),
    ];
    for gpu in gpus() {
        // Else the CPU draws until the shader is ready.
        let mut gpu = gpu.that_waits();
        for text in &shows {
            let program = Program {
                text,
                size: Size::Of(96, 64),
            };
            let mut in_ticks = |ticks| {
                let begun = gpu.handed_over();
                let with = run_on(&program, &Recording::ticks(ticks), &mut gpu);
                assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
                gpu.handed_over() - begun
            };
            // In the first ticks the GPU asks, as it does not know yet that the show draws, nor how much room that needs.
            let [_, four, nine] = [2, 4, 9].map(&mut in_ticks);
            assert_eq!(nine - four, 5, "{text}");
        }
        assert_eq!(gpu.begun_again(), 0);
    }
}

/// Drawings that the GPU cannot draw where `x` is not finite: it lies in what is drawn into, or a `:fragment` gives it. What comes
/// of them goes into cells and into a number, and that into what the program holds.
fn with_a_number(x: &str) -> Vec<String> {
    let begins = format!(
        "{TYPES}
         (let [t (+ (prev t 0) 1) h (* 0.015625 (float t)) x {x} n (+ (prev n 0) (if (= (mod t 2) 0) 3 1))
               b (generate (rel 1.0) (fn [p] (rgba 0.25 0.5 0.125 0.5))) g (generate (rel 1.0) (fn [p] (rgba x 0.5 h 0.5)))
               m (mesh [(V :pos (vec2 -9.0 -0.75) :color (rgba 0.0 0.25 0.5 0.5)) (V :pos (vec2 9.0 -0.75) :color (rgba 0.0 0.25 0.5 0.5))
                        (V :pos (vec2 0.0 99.0) :color (rgba 0.0 0.25 0.5 0.5))])"
    );
    let gives = [
        "d (draw m :into g)] (+ d (* 0.5 b)))",
        "d (draw m :fragment (fn [v i] (rgba 0.25 x 0.5 1.0)) :into b) e (draw m :into (* 0.5 d))] (+ d e))",
        "d (draw m :into g) s (+ (* 0.5 (prev s b)) d) u (+ (* 0.25 (prev u b)) (* (float n) s))] (- s u))",
        "d (draw m :into g) s (reset-when (= t 5) (+ (* 0.5 (prev s b)) d)) l (for-each [k (range 3)] (let [o (+ (* 0.5 (prev o b)) (* (float (+ k n)) s))] o))]
           (or-else (at l 1) b))",
        "d (draw m :into (prev e b)) e (+ (* 0.5 d) (* 0.5 g))] (+ d e))",
        // The CPU reads a raster of the tick before once the drawing was wrong.
        "d (draw m :into g) f (generate (rel 1.0) (fn [p] (+ p.uv.x (* p.uv.y h)))) z (generate (rel 1.0) (fn [p] 0.25))
           s (mean (prev f z) :else 0.0)] (* s d))",
        "d (draw m :into g) z (generate (rel 1.0) (fn [p] (+ p.uv.x (* p.uv.y h)))) u (+ (* 0.5 (prev u z)) z)
           s (mean (prev u z) :else 0.0) k (+ (prev k 0.0) (readback s 0.0))] (* k d))",
    ];
    gives.map(|gives| format!("{begins} {gives}")).to_vec()
}

/// GPU-09, FINITE-05: where the CPU has to draw, the picture is right, and so are the cells and what comes after it, also where
/// that is heard only once others have been computed of it. The GPU is asked at once from then on.
#[test]
fn what_the_gpu_could_not_draw_leaves_nothing_behind() {
    // In one tick, in some, and in all: then it says so in the first tick, in which it is asked.
    for (x, least) in [
        ("(/ 1.0 (float (- t 4)))", 4),
        ("(/ 1.0 (float (mod t 3)))", 4),
        ("(/ 1.0 0.0)", 0),
    ] {
        let mut begun_again = 0;
        for text in with_a_number(x) {
            let program = Program {
                text: &text,
                size: Size::Of(8, 4),
            };
            let recording = Recording::ticks(9);
            let without = run(&program, &recording);
            assert!(
                matches!(without, Outcome::Values { .. }),
                "{text}: {without:?}"
            );
            // Each time one that has not drawn yet.
            for gpu in gpus() {
                let mut gpu = gpu.that_waits();
                let with = run_on(&program, &recording, &mut gpu);
                // By what is shown, so that 0.0 and -0.0 are two.
                assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
                let again = gpu.begun_again();
                assert!(again <= 2, "{again} times, {text}");
                begun_again += again;
            }
        }
        assert!(begun_again >= least, "{begun_again} times where x is {x}");
    }
}

/// Where the triangles of a raster suddenly cover far more than in the ticks before, the lists have no room for that. The
/// picture is the same as where the GPU says so of each drawing at once, and the next time they have it.
#[test]
fn what_beats_has_room_the_next_time() {
    let text = format!("{TYPES} {OF_A_RASTER}");
    let text = text.replace(
        "(+ v.pos i.at)",
        "(+ (* (if (= (mod t 12) 5) 8.0 1.0) v.pos) i.at)",
    );
    // The CPU also reads a raster of the tick before.
    let read = text.replace("\n      b)", "\n      (* b (mean (prev r z) :else 0.0)))");
    let read = read.replace(
        " at (gen",
        " r (generate (rel 1.0) (fn [p] (+ h p.uv.x))) z (generate (rel 1.0) (fn [p] 0.25)) at (gen",
    );
    assert!(read.contains("(mean (prev r") && read.contains(" r (generate"));
    for text in [&text, &read] {
        let program = Program {
            text,
            size: Size::Of(96, 64),
        };
        let recording = Recording::ticks(60);
        for (asks, gpu) in gpus().into_iter().zip(gpus()) {
            let mut asks = asks::Asks(asks.that_waits());
            let at_once = run_on(&program, &recording, &mut asks);
            assert!(matches!(at_once, Outcome::Values { .. }), "{at_once:?}");
            assert_eq!(asks.0.begun_again(), 0);
            let mut gpu = gpu.that_waits();
            let later = run_on(&program, &recording, &mut gpu);
            assert_eq!(format!("{later:?}"), format!("{at_once:?}"), "{text}");
            assert_eq!(gpu.begun_again(), 1);
        }
    }
}
