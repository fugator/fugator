//! Kernels that come again in the next tick: the GPU still knows them. What a program gives is not stated here (AGENTS.md rule
//! 30): the CPU gives the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use gpus::gpus;

/// All sorts of shaders, whose numbers from outside are others in each tick.
const PROGRAMS: [&str; 5] = [
    // Rasters, and what is lifted over them; one comes from the GPU in some ticks and from the CPU in others.
    "(let [t (+ (prev t 0) 1) h (* 0.1 (float t)) even (= (mod t 2) 0)
           a (generate (rel 1.0) (fn [p] (rgba p.uv.x h p.uv.y 1.0)))
           b (if even a (fill (rel 1.0) (rgba h 0.5 0.25 1.0)))
           c (generate (rel 1.0) (fn [p] (+ (* 0.5 (texel b p.px)) (* h (sample (prev c a) p.uv)))))]
       (+ (* c h) (select (> (generate (rel 1.0) (fn [p] (* h p.uv.x))) 0.2) a b)))",
    // Numbers that a cell does not take, and those of colours one by one.
    "(let [t (+ (prev t 0) 1) h (float t)
           a (generate (rel 1.0) (fn [p] (/ (+ h p.uv.x) (if (< (+ p.px.x p.px.y) (mod t 4)) 0.0 1.0))))
           c (generate (rel 1.0) (fn [p] (rgba (texel a p.px) h 0.0 1.0)))
           s (+ (* 0.5 (prev s a)) a) d (+ (* 0.5 (prev d c)) c)]
       (generate (rel 1.0) (fn [p] (let [q (texel d p.px)] (+ (texel s p.px) q.g)))))",
    // Loops, lists and a case.
    "(let [t (+ (prev t 0) 1) h (float t) xs (bounded [h 2.0 (* h h)] 5)]
       (generate (rel 1.0) (fn [p] (fold 0.0 xs (fn [s x] (if (> p.uv.x 0.3) (+ (* 0.5 s) x) (max s (* x p.uv.y))))))))",
    // Shapes in every sort, with a slot and without, onto a colour and onto more than that.
    "(defrecord V (pos Vec2) (color Color)) (defrecord S (curve (Curve Vec2)) (width Float) (color Color))
     (let [h (+ (prev h 0.0) 0.125)
           strich (S :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 h) (vec2 3.5 -0.5)]) :width 1.0 :color (rgba h 0.5 0.0 0.5))
           dreieck (mesh [(V :pos (vec2 h -0.75) :color (rgba 0.0 h 0.5 0.5)) (V :pos (vec2 0.9 -0.75) :color (rgba 0.0 0.25 0.5 0.5))
                          (V :pos (vec2 0.0 0.9) :color (rgba 0.0 0.25 h 0.5))])
           a (draw-strokes [strich]) b (draw-strokes [strich] :fragment (fn [s k] (* h s.color)) :into a)]
       (draw dreieck :fragment (fn [f i] (* h f.color)) :into (draw dreieck :into b)))",
    // The corners of a crowd.
    "(defrecord V (pos Vec2) (color Color))
     (let [h (+ (prev h 0.0) 0.125) n (generate (pixels 20 20) (fn [p] (* h p.uv.x)))
           dreieck (mesh [(V :pos (vec2 h -0.75) :color (rgba 0.0 0.25 0.5 0.5)) (V :pos (vec2 0.9 -0.75) :color (rgba 0.0 0.25 0.5 0.5))
                          (V :pos (vec2 0.0 0.9) :color (rgba 0.0 0.25 0.5 0.5))])]
       (draw dreieck :instances n :vertex (fn [v i] (with v :pos (vec2 (* i v.pos.x) (* 0.5 v.pos.y))))))",
];

fn program(text: &str) -> Program<'_> {
    Program {
        size: Size::Of(24, 16),
        ..Program::new(text)
    }
}

/// A shader is written down in the first ticks and never again, whatever numbers the kernel takes from outside, and also not where
/// another program ran meanwhile.
#[test]
fn a_shader_is_written_down_once() {
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        for text in PROGRAMS {
            let begun = gpu.written();
            // Which passes the GPU computes together also hangs on what it found in the tick before.
            let written = [8, 16, 16].map(|ticks| {
                let given = run_on(&program(text), &Recording::ticks(ticks), &mut gpu);
                assert!(matches!(given, Outcome::Values { .. }), "{given:?}\n{text}");
                gpu.written()
            });
            assert!(written[0] > begun, "{text}");
            assert_eq!(written, [written[0]; 3], "{text}");
        }
        let all = gpu.written();
        for text in PROGRAMS {
            run_on(&program(text), &Recording::ticks(2), &mut gpu);
        }
        assert_eq!(gpu.written(), all);
    }
}

/// Whoever asks for the shader of a kernel goes over its steps only as long as the kernel is new: a tick more asks no more for it.
/// Those of a drawing are new in each tick.
#[test]
fn the_shader_of_a_kernel_that_stays_is_found_at_once() {
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        for text in PROGRAMS.into_iter().filter(|text| !text.contains("(draw")) {
            // Which passes can be computed together the GPU finds out in the first run.
            let [_, short, long] = [16, 16, 48].map(|ticks| {
                let begun = gpu.gone_over();
                run_on(&program(text), &Recording::ticks(ticks), &mut gpu);
                gpu.gone_over() - begun
            });
            assert!(short > 0, "{text}");
            assert_eq!(long, short, "{text}");
        }
    }
}

/// Two kernels that are the same but for one thing have a shader each: in turns they give what they give on the CPU.
#[test]
fn what_is_almost_the_same_is_another_one() {
    let bodies = [
        // The bits of a number in the text.
        ["(/ p.uv.x 0.0)", "(/ p.uv.x -0.0)"],
        ["(+ p.uv.x 1.0)", "(+ p.uv.x 1.0000001)"],
        // The type of what comes from outside, a value or a raster.
        ["(- k)", "(- x)"],
        ["(= k (+ k p.px.x))", "(= x (+ x p.uv.x))"],
        ["(- (texel i p.px))", "(- (texel f p.px))"],
        ["(texel b p.px)", "(texel i p.px)"],
        // An operator, a place, an edge and which texel is read.
        ["(min p.uv.x 0.5)", "(max p.uv.x 0.5)"],
        ["p.px.x", "p.px.y"],
        ["p.uv.x", "p.px.x"],
        ["p.size.x", "p.px.x"],
        [
            "(texel f (+ p.px (ivec2 3 0)) :edge :wrap)",
            "(texel f (+ p.px (ivec2 3 0)) :edge :clamp)",
        ],
        ["(sample f p.uv)", "(sample f p.uv :filter :nearest)"],
        // Which numbers are a colour.
        ["(rgba 0.1 0.2 0.3 0.4)", "(W :a 0.1 :b 0.2 :c 0.3 :d 0.4)"],
        [
            "(let [q (texel c p.px)] q.g)",
            "(let [q (texel v p.px)] q.b)",
        ],
        // The number of a state, and the order of two branches.
        ["(if (< p.uv.x 0.5) x 0.25)", "(if (< p.uv.x 0.5) 0.25 x)"],
    ];
    let text = |body: &str| {
        format!(
            "(defrecord W (a Float) (b Float) (c Float) (d Float))
             (let [k (+ (prev k 0) 3) x (* 0.3 (float k))
                   i (generate (rel 1.0) (fn [p] (+ k p.px.x))) f (generate (rel 1.0) (fn [p] (+ x p.uv.x)))
                   b (generate (rel 1.0) (fn [p] (> p.uv.x 0.5)))
                   c (generate (rel 1.0) (fn [p] (rgba x p.uv.x p.uv.y 1.0))) v (generate (rel 1.0) (fn [p] (W :a x :b p.uv.x :c p.uv.y :d 1.0)))]
               (generate (rel 1.0) (fn [p] {body})))"
        )
    };
    for mut gpu in gpus() {
        for two in &bodies {
            for body in [two[0], two[1], two[0]] {
                let text = text(body);
                let ticks = Recording::ticks(2);
                let [with, without] = [
                    run_on(&program(&text), &ticks, &mut gpu),
                    run(&program(&text), &ticks),
                ];
                assert!(
                    matches!(without, Outcome::Values { .. }),
                    "{without:?}\n{text}"
                );
                // By what is shown, so that 0.0 and -0.0 are two.
                assert_eq!(format!("{with:?}"), format!("{without:?}"), "{body}");
            }
        }
    }
}
