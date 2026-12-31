//! What little the CPU needs of a raster on the GPU comes back without all of its texels: what an aggregate gives over them,
//! and a texel alone. What a program gives is not stated here (AGENTS.md rule 30): the CPU gives the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::Gpu;
use gpus::gpus;

/// Rasters of this size, and `n`, how many texels they have. Their numbers are of many sizes, so that another order of the
/// steps gives another sum; `w` has texels that are not finite, another one in each tick; `y` has zeros of both signs, and `m`
/// only -0.0; `b` and `a` lie below and above zero; `o` holds at the last texel alone; `l` are records.
fn rasters(size: &str, texels: usize) -> String {
    let sides: Vec<&str> = size.trim_end_matches(')').split(' ').skip(1).collect();
    let index = match sides[..] {
        [w, h, _] => format!("(+ p.px.x (* {w} (+ p.px.y (* {h} p.px.z))))"),
        _ => format!("(+ p.px.x (* {} p.px.y))", sides[0]),
    };
    format!(
        "t (+ (prev t 0) 1) h (float t) n {texels}
         i (generate {size} (fn [p] (let [k {index}] (- (mod (* 7919 (+ k t)) 10007) 5000))))
         f (generate {size} (fn [p] (let [k (float (texel i p.px)) big (= (mod (texel i p.px) 3) 0)]
             (if big (* 1234.567 k) (/ k 4096.0)))))
         w (generate {size} (fn [p] (let [k (texel i p.px)]
             (if (= (mod k 101) 0) (/ 1.0 0.0) (if (= (mod k 103) 1) (/ 0.0 0.0) (texel f p.px))))))
         z (generate {size} (fn [p] (/ (float (texel i p.px)) 0.0)))
         y (generate {size} (fn [p] (* 0.0 (texel f p.px))))
         m (generate {size} (fn [p] (* -0.0 (+ 1.0 (abs (texel f p.px))))))
         b (generate {size} (fn [p] (- -1.0 (abs (texel f p.px)))))
         a (generate {size} (fn [p] (+ 1.0 (abs (texel f p.px)))))
         o (generate {size} (fn [p] (= {index} (- n 1))))
         v (generate {size} (fn [p] (vec3 (texel f p.px) h (* 0.3 (float (texel i p.px))))))
         c (generate {size} (fn [p] (rgba (* 0.001 (texel f p.px)) 0.3 (* 0.0001 (float (texel i p.px))) 1.0)))
         l (generate {size} (fn [p] (L :color (texel c p.px) :far (texel f p.px) :many (texel i p.px))))"
    )
}

const HEAD: &str =
    "(defrecord L (color Color) (far Float) (many Int))\n(defrecord V (pos Vec2) (color Color))";

/// The program with this value and these rasters.
fn program_of(size: &str, texels: usize, gives: &str) -> String {
    let let_them = rasters(size, texels);
    format!("{HEAD}\n(let [{let_them}] {gives})")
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
        "(max-of b :else 0.0)",
        "(min-of a :else 0.0)",
        "(sum i)",
        "(sum (* 1000003 i))",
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
        "(sum m)",
        "(mean m :else 1.0)",
        "(any o)",
        "(any (< f -9000000.0))",
        "(all o)",
        "(all (not o))",
        "(all (< b 0.0))",
        "(sum v)",
        "(mean v :else (vec3 0.0 0.0 0.0))",
        "(mean v.z :else 0.0)",
        "(sum c)",
        "(mean c :else (rgba 0.0 0.0 0.0 0.0))",
        "(max-of c.b :else 0.0)",
        "(+ (sum l.color) (rgba 1.0 (max-of l.far :else 0.0) (float (sum l.many)) 0.0))",
        "(let [d (draw (mesh [(V :pos (vec2 -1.5 -0.8) :color (rgba 0.9 0.3 0.1 0.5)) (V :pos (vec2 1.2 0.1) :color (rgb 0.1 0.8 0.2))
             (V :pos (vec2 0.1 0.9) :color (rgb 0.3 0.4 0.9))]) :into c)] (+ (sum d) (texel d (ivec2 0 9))))",
        "(generate (pixels 5 3) (fn [p] (+ p.uv.x (mean f :else 0.0) (max-of f :else 0.0))))",
        "(+ (* 0.5 f) (mean f :else 0.0))",
        "(let [s (sum c)] (+ (* 0.001 s) c))",
    ];
    for mut gpu in gpus().into_iter().filter(Gpu::is_software) {
        for (size, texels) in sizes {
            for gives in gives {
                // Drawings have two directions.
                if gives.contains("(draw ") && size.starts_with("(vox") {
                    continue;
                }
                let text = program_of(size, texels, gives);
                is_the_same(&mut gpu, &text, 3);
            }
        }
    }
}

fn is_the_same(gpu: &mut Gpu, text: &str, ticks: usize) {
    let program = Program {
        text,
        size: Size::Of(7, 5),
    };
    let recording = Recording::ticks(ticks);
    let with = run_on(&program, &recording, gpu);
    let without = run(&program, &recording);
    assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
    // By what is shown, so that 0.0 and -0.0 are two.
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
}

/// RASTER-55, COLL-52: no row of the GPU is so long as these rasters have texels, and still only the value comes back.
#[test]
fn a_raster_with_more_texels_than_a_row_may_have_is_the_same() {
    for mut gpu in gpus().into_iter().filter(Gpu::is_software) {
        for (size, index) in [
            ("(pixels 4101 2099)", "(+ p.px.x (* 4101 p.px.y))"),
            (
                "(vox 257 130 259)",
                "(+ p.px.x (* 257 (+ p.px.y (* 130 p.px.z))))",
            ),
        ] {
            let text = format!(
                "(let [f (generate {size} (fn [p] (/ (float (mod (* 7919 {index}) 10007)) 4096.0)))]
                   [(sum f) (max-of f :else 0.0)])"
            );
            let begun = gpu.travelled().down;
            is_the_same(&mut gpu, &text, 1);
            let down = gpu.travelled().down - begun;
            assert!(down < 4096, "{text}: {down} bytes come back");
        }
    }
}

/// GPU-09: where a program reads some texels of a raster in each tick, the CPU soon has them all if the raster stands, and
/// waits for the GPU no more.
#[test]
fn of_a_raster_that_stands_all_texels_come_soon() {
    for mut gpu in gpus() {
        let text =
            "(let [t (+ (prev t 0) 1) r (generate (pixels 300 220) (fn [p] (* p.uv.x p.uv.y)))]
                      (texel r (ivec2 t 3)))";
        let mut in_ticks = |ticks| {
            let begun = gpu.handed_over();
            is_the_same(&mut gpu, text, ticks);
            gpu.handed_over() - begun
        };
        assert_eq!(in_ticks(12), in_ticks(30), "{text}");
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
            let text = program_of(size, 640 * 110, body);
            let begun = gpu.travelled().down;
            let ticks = 4;
            if gpu.is_software() {
                is_the_same(&mut gpu, &text, ticks);
            } else {
                let program = Program::new(&text);
                let with = run_on(&program, &Recording::ticks(ticks), &mut gpu);
                assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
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

/// GPU-53, GPU-57, GPU-59: behind a `readback` it is the same, a tick later or several, also beside itself, in a record, in
/// each element of a `for-each`, over a swap and after a restart, and where it is not finite.
#[test]
fn a_readback_gives_the_same_later() {
    const COLOR: &str = "(rgba 0.1 0.2 0.3 0.4)";
    let held = [
        ("Float", "(sum f)", "0.5"),
        ("Float", "(mean w :else 0.0)", "0.5"),
        ("Float", "(max-of z :else 0.0)", "0.5"),
        ("Float", "(texel w (ivec2 (* 101 t) 0))", "0.25"),
        ("Int", "(sum i)", "3"),
        ("Bool", "(any (> w (* 1000.0 h)))", "true"),
        (
            "Vec3",
            "(mean v :else (vec3 0.0 0.0 0.0))",
            "(vec3 0.1 0.2 0.3)",
        ),
        ("Color", "(sum c)", COLOR),
        ("Color", "(sample c (vec2 (* 0.1 h) 0.3))", COLOR),
        // What the CPU computes of them once they have come: a colour stays in its format there (GPU-61).
        ("Color", "(* (sum c) 0.3)", COLOR),
        (
            "Float",
            "(if (> t 3) (max 0.1 (mean w :else 0.0)) (* 2.0 (sum f)))",
            "0.5",
        ),
    ];
    for mut gpu in gpus().into_iter().filter(Gpu::is_software) {
        for (sort, of, start) in held {
            for gives in [
                format!("(readback {of} {start})"),
                format!("(let [q {of}] [(readback q {start} :delay 2) (readback q {start})])"),
                format!("(for-each [k [1 2]] (readback {of} {start} :delay 3))"),
                format!("(H :now {of} :before (readback {of} {start}))"),
            ] {
                let head = format!("(defrecord H (now (GpuValue {sort})) (before {sort}))");
                // Of a small raster all texels come.
                for (size, many) in [("(pixels 300 220)", 300 * 220), ("(pixels 40 30)", 40 * 30)] {
                    let program = program_of(size, many, &gives);
                    let text = format!("{head}\n{program}");
                    let anew = text.replace("4096.0", "1024.0");
                    let text = format!("{text}\n;; === swap 3\n{anew}\n;; === restart 5\n{text}");
                    is_the_same(&mut gpu, &text, 7);
                }
            }
        }
    }
}

/// GPU-53: a program that uses the value of a raster only behind a `readback` waits for the GPU no more often than without.
#[test]
fn a_readback_waits_for_nothing() {
    for mut gpu in gpus() {
        let mut in_ticks = |of: &str, ticks| {
            let text = format!(
                "(let [t (+ (prev t 0) 1) h (* 0.1 (float t))
                       r (generate (pixels 300 220) (fn [p] (* h p.uv.x p.uv.y)))]
                   (* r {of}))"
            );
            let begun = gpu.handed_over();
            is_the_same(&mut gpu, &text, ticks);
            gpu.handed_over() - begun
        };
        let mut in_a_tick = |of| in_ticks(of, 9) - in_ticks(of, 5);
        let without = in_a_tick("0.5");
        for of in [
            "(readback (mean r :else 0.0) 0.5)",
            "(+ (readback (sum r) 0.5) (readback (max-of r :else 0.0) 0.5 :delay 2) (readback (texel r (ivec2 t 3)) 0.5))",
            "(readback (* 2.0 (max 0.1 (mean r :else 0.0))) 0.5)",
        ] {
            assert_eq!(in_a_tick(of), without, "{of}");
        }
        assert!(in_a_tick("(mean r :else 0.0)") > without);
    }
}
