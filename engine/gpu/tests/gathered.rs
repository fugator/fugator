//! What little the CPU needs of a raster on the GPU comes back without all of its texels: what an aggregate gives over them,
//! and a texel alone. What a program gives is not stated here (AGENTS.md rule 30): the CPU gives the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::Gpu;
use gpus::gpus;

/// Rasters of this size, and `n`, how many texels they have. Their numbers are of many sizes, so that another order of the
/// steps gives another sum; `w` has texels that are not finite, another one in each tick, and `o` one alone at its end.
fn rasters(size: &str, texels: usize) -> String {
    let index = match size.starts_with("(vox") {
        true => "(+ p.px.x (* 41 (+ p.px.y (* 41 p.px.z))))",
        false => "(+ p.px.x (* (size-of-x) p.px.y))",
    };
    let across = size.split(' ').nth(1).expect("its first side");
    let index = index.replace("(size-of-x)", across);
    format!(
        "t (+ (prev t 0) 1) h (float t) n {texels}
         i (generate {size} (fn [p] (let [k {index}] (- (mod (* 7919 (+ k t)) 10007) 5000))))
         f (generate {size} (fn [p] (let [k (float (texel i p.px)) big (= (mod (texel i p.px) 3) 0)]
             (if big (* 1234.567 k) (/ k 4096.0)))))
         w (generate {size} (fn [p] (let [k (texel i p.px)]
             (if (= (mod k 101) 0) (/ 1.0 0.0) (if (= (mod k 103) 1) (/ 0.0 0.0) (texel f p.px))))))
         z (generate {size} (fn [p] (/ (float (texel i p.px)) 0.0)))
         y (generate {size} (fn [p] (* 0.0 (texel f p.px))))
         o (generate {size} (fn [p] (= {index} (- n 1))))
         v (generate {size} (fn [p] (vec3 (texel f p.px) h (* 0.3 (float (texel i p.px))))))
         c (generate {size} (fn [p] (rgba (* 0.001 (texel f p.px)) 0.3 (* 0.0001 (float (texel i p.px))) 1.0)))"
    )
}

/// RASTER-33, RASTER-55, COLL-52, COLL-77: what an aggregate gives over a raster on the GPU has the bits of the CPU, however many
/// texels there are, whatever they are made of, and wherever the value is read.
#[test]
fn an_aggregate_is_the_same_on_the_gpu() {
    let sizes = [
        ("(pixels 16 16)", 256),
        ("(pixels 255 257)", 255 * 257),
        ("(pixels 256 256)", 256 * 256),
        ("(pixels 257 256)", 257 * 256),
        ("(pixels 1 70001)", 70001),
        ("(pixels 512 129)", 512 * 129),
        ("(vox 41 41 41)", 41 * 41 * 41),
    ];
    let gives = [
        "(sum f)",
        "(mean f :else 0.0)",
        "(min-of f :else 0.0)",
        "(max-of f :else 0.0)",
        "(sum i)",
        "(mean i :else 0)",
        "(min-of i :else 0)",
        "(max-of i :else 0)",
        "(count i)",
        "(sum w)",
        "(min-of w :else 0.0)",
        "(max-of w :else 0.0)",
        "(max-of z :else 0.0)",
        "(min-of y :else 1.0)",
        "(max-of y :else 1.0)",
        "(sum y)",
        "(any o)",
        "(all o)",
        "(all (not o))",
        "(sum v)",
        "(mean v :else (vec3 0.0 0.0 0.0))",
        "(mean v.z :else 0.0)",
        "(sum c)",
        "(mean c :else (rgba 0.0 0.0 0.0 0.0))",
        "(max-of c.b :else 0.0)",
        "(generate (pixels 5 3) (fn [p] (+ p.uv.x (mean f :else 0.0) (max-of f :else 0.0))))",
        "(+ (* 0.5 f) (mean f :else 0.0))",
        "(let [m (sum c)] (+ (* 0.001 m) c))",
    ];
    for mut gpu in gpus().into_iter().filter(Gpu::is_software) {
        for (size, texels) in sizes {
            for gives in gives {
                let text = format!("(let [{}] {gives})", rasters(size, texels));
                let program = Program {
                    text: &text,
                    size: Size::Of(7, 5),
                };
                let recording = Recording::ticks(3);
                let with = run_on(&program, &recording, &mut gpu);
                let without = run(&program, &recording);
                assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
                // By what is shown, so that 0.0 and -0.0 are two.
                assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            }
        }
    }
}

/// GPU-09: of a raster over which the CPU only needs an aggregate, or a few texels, no more than that comes back. Where a
/// program asks for many texels one by one, all come at once.
#[test]
fn only_what_is_asked_for_comes_back() {
    let many: String = (0..9)
        .map(|k| format!(" (texel f (ivec2 {k} 3))"))
        .collect();
    let bodies = [
        ("(sum f)".to_string(), 0),
        ("(mean c :else (rgba 0.0 0.0 0.0 0.0))".to_string(), 0),
        (
            "(+ (min-of f :else 0.0) (max-of f :else 0.0) (float (count f)))".to_string(),
            0,
        ),
        ("(texel f (ivec2 100 41))".to_string(), 0),
        ("(sample c (vec2 0.3 0.7))".to_string(), 0),
        (
            "(for-each [k (range 100)] (texel f (ivec2 k k) :edge :wrap))".to_string(),
            0,
        ),
        (format!("(+{many})"), 1),
    ];
    let size = "(pixels 640 110)";
    for mut gpu in gpus() {
        for (body, back) in &bodies {
            let text = format!("(let [{}] {body})", rasters(size, 640 * 110));
            let program = Program {
                text: &text,
                size: Size::Of(7, 5),
            };
            let begun = gpu.travelled().down;
            let ticks = 4;
            let with = run_on(&program, &Recording::ticks(ticks), &mut gpu);
            assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
            if gpu.is_software() {
                let without = run(&program, &Recording::ticks(ticks));
                assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            }
            let down = (gpu.travelled().down - begun) / ticks as u64;
            let texels = back * 640 * 110 * 4;
            assert!(
                (texels..texels + 4096).contains(&down),
                "{body}: {down} bytes come back in a tick"
            );
        }
    }
}
