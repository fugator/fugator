//! What a GPU draws beside what the CPU draws (ADR-0184 sentence 3). What a drawing shows is not stated here (AGENTS.md
//! rule 30), only how far the two may lie apart: a probe near an edge may lie on its other side (GPU-90), and a colour may
//! have another last digit (AN-03). A GPU made of software gives each colour to the bit, as every step to it rounds alike.

#[path = "../../tests/shared/figure.rs"]
mod figure;
#[path = "shared/gpus.rs"]
mod gpus;
#[path = "../../tests/shared/scenes.rs"]
mod scenes;

use std::ops::ControlFlow;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use figure::{MOVES, figure};
use fugator::command::Opened;
use fugator::drawing::Drawing;
use fugator::kernel::{Blocks, Computed, Device, Given, Kept, Kernel, Outside, Refusal};
use fugator::typeface::{Contour, Face, Faces, Joined, Measures, Outline, Part, Run, Typeface};
use fugator::{Outcome, Program, Recording, Size, run, run_each, run_in_blocks, run_on};
use fugator_gpu::{Compared, Gpu, open_telling};
use gpus::gpus;
use scenes::Dice;

/// How many random programs each test draws; and how many with a `:fragment`, which has a shader of its own each time.
const SCENES: u64 = 250;
const WITH_A_SLOT: u64 = 48;
/// Each has a shader for its corners and one for its colours, which a GPU compiles.
const CROWDS: u64 = 100;

/// Draws all of these on every GPU; the GPU leaves none to the CPU and gives no texel another colour that nothing explains,
/// and one made of software none with another last digit, but where `:fragment` takes a sine (AN-03).
fn compared(count: u64, scenes: impl Fn(u64) -> (String, [u32; 2])) -> Vec<Compared> {
    compared_with(None, count, scenes)
}

/// The same with this font, or with the test font.
fn compared_with(
    font: Option<Face>,
    count: u64,
    scenes: impl Fn(u64) -> (String, [u32; 2]),
) -> Vec<Compared> {
    let faces = Faces::from(font);
    let gpus = gpus().into_iter().map(|gpu| {
        let is_software = gpu.is_software();
        let mut compared = Compared::on(gpu);
        for seed in 1..=count {
            let (text, [width, height]) = scenes(seed);
            let program = Program {
                text: &text,
                size: Size::Of(width, height),
            };
            let rounded = compared.drawn.rounded;
            let (recording, device) = (Recording::ticks(1), Some(&mut compared as _));
            let outcome = run_each(&program, &faces, &recording, device, &mut |_| {
                ControlFlow::Continue(())
            });
            let is_drawn = matches!(outcome, Outcome::Values { .. });
            assert!(is_drawn, "{seed}: {outcome:?}\n{text}");
            // Some draw twice.
            let is_there = compared.drawn.drawings as u64 >= seed && compared.drawn.refused == 0;
            assert!(is_there, "{text}");
            assert_eq!(compared.drawn.other, 0, "{seed}, {width}x{height}: {text}");
            let is_exact = is_software && !text.contains("(sin ");
            assert!(
                !is_exact || compared.drawn.rounded == rounded,
                "{seed}, {width}x{height}: {text}"
            );
        }
        println!("{}", compared.counted());
        compared
    });
    gpus.collect()
}

/// GPU-90, DRAW-35, DRAW-40 to DRAW-43, DRAW-47, DRAW-53, DRAW-58: only a texel with a probe near an edge can have another
/// colour, and few do.
#[test]
fn a_gpu_draws_what_the_cpu_draws() {
    for Compared { drawn, .. } in compared(SCENES, |seed| Dice::new(seed).colors()) {
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
    }
}

/// DRAW-34, DRAW-44, DRAW-65: the same with `:fragment`, onto any fields.
#[test]
fn a_gpu_draws_what_a_slot_gives() {
    for Compared { drawn, .. } in compared(WITH_A_SLOT, |seed| Dice::new(seed).scene()) {
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
    }
}

/// DRAW-26, DRAW-29, DRAW-41, ADR-0119: where the instances of a mesh lie on the GPU, it computes the corners as the CPU would,
/// and draws from them what it draws from those of the CPU. Few drawings it leaves, as where a corner lies too far away.
#[test]
fn a_gpu_draws_the_corners_that_it_computes() {
    for gpu in gpus() {
        let is_software = gpu.is_software();
        let mut compared = Compared::on(gpu);
        for seed in 1..=CROWDS {
            let (text, [width, height]) = Dice::new(seed).crowd();
            let program = Program {
                text: &text,
                size: Size::Of(width, height),
            };
            let before = compared.drawn;
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            let is_drawn = matches!(outcome, Outcome::Values { .. });
            assert!(is_drawn, "{seed}: {outcome:?}\n{text}");
            assert_eq!(
                (compared.other, compared.drawn.other),
                (0, 0),
                "{seed}, {width}x{height}: {text}"
            );
            let is_exact = is_software && !text.contains("(sin ");
            let rounded = compared.drawn.rounded - before.rounded;
            assert!(
                !is_exact || rounded == 0,
                "{seed}, {width}x{height}: {text}"
            );
        }
        println!("{}", compared.counted());
        let drawn = compared.drawn;
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
        assert!(drawn.with_corners as u64 > CROWDS * 9 / 10, "{drawn:?}");
    }
}

/// DRAW-26, DRAW-29, DRAW-34, ADR-0119: a GPU also computes the corners of a mesh that has very many of them, for one instance or
/// those of a list. From the second tick on it reads what stands of the mesh from where it lies there.
#[test]
fn a_gpu_bends_a_large_mesh() {
    let turns = ":camera (camera :eye (vec3 (sin t) 0.0 2.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 60.0) :depth true";
    for (instances, options, there) in [
        ("", MOVES.to_string(), 4),
        ("", format!("{MOVES} {turns}"), 4),
        (
            ":instances [0.0 1.0 2.0]",
            format!("{MOVES} :blend :add"),
            4,
        ),
        ("", turns.to_string(), 3),
    ] {
        let text = figure(1500, instances, &options);
        let program = Program {
            text: &text,
            size: Size::Of(320, 180),
        };
        for gpu in gpus() {
            let is_software = gpu.is_software();
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(4), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let drawn = compared.drawn;
            assert_eq!((drawn.with_corners, drawn.other), (there, 0), "{drawn:?}");
            assert_eq!((compared.other, drawn.refused), (0, 0), "{drawn:?}");
            assert!(!is_software || drawn.rounded == 0, "{drawn:?}");
        }
    }
}

/// Triangles in one colour, one for each texel of a raster of these sides, with a `:vertex` that gives `pos` this.
fn of_a_raster(sides: [u32; 2], pos: &str) -> String {
    let [columns, rows] = sides;
    let corners = ["-1.0 -1.0", "1.0 -1.0", "0.0 1.0"];
    let corners = corners.map(|at| format!("(V :pos (vec2 {at}) :color (rgba 0.5 0.25 0.0 0.5))"));
    format!(
        "(defrecord V (pos Vec2) (color Color))
         (let [n (+ (prev n 0.0) 1.0) endless (/ 1.0 (- n n))
               at (generate (pixels {columns} {rows}) (fn [p] (vec2 (- p.uv.x 0.5) (- p.uv.y 0.5))))]
           (draw (mesh [{}]) :instances at :vertex (fn [v i] (with v :pos {pos}))))",
        corners.join(" ")
    )
}

/// ADR-0119, DRAW-34: how many tiles the triangles lie in, whose corners the GPU has, shows only while it draws. It draws them
/// also where these are far more than in the tick before, and leaves them to the CPU where they are too many or where a corner
/// lies too far away.
#[test]
fn the_lists_of_the_tiles_get_the_room_that_they_need() {
    // The raster stands, also once the CPU has asked for its texels.
    let grows = "(+ i (* (* 0.02 (* n (* n n))) v.pos))";
    let thin = "(vec2 (+ i.x (* 4.0 v.pos.x)) (+ i.y (+ (* 4.0 v.pos.x) (* 0.001 v.pos.y))))";
    let far = "(+ i (* 3000.0 v.pos))";
    // Only in the first two ticks.
    let comes = "(+ i (* (if (< n 3.0) 3000.0 0.1) v.pos))";
    let none = "(+ i (* (if (< i.x 0.0) endless 0.1) v.pos))";
    for (pos, [width, height], ticks, there) in [
        (grows, [320, 200], 4, 4),
        // Thin ones from corner to corner, for whose tiles there is no room.
        (thin, [1024, 640], 1, 0),
        (far, [64, 40], 1, 0),
        (comes, [64, 40], 5, 3),
        // Nothing is seen of a triangle with a corner that is not finite.
        (none, [64, 40], 1, 1),
    ] {
        let text = of_a_raster([24, 24], pos);
        let program = Program {
            text: &text,
            size: Size::Of(width, height),
        };
        for gpu in gpus() {
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(ticks), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let drawn = compared.drawn;
            assert_eq!(
                (drawn.with_corners, drawn.other),
                (there, 0),
                "{pos}: {drawn:?}"
            );
            assert_eq!(drawn.refused > 0, there < ticks, "{pos}: {drawn:?}");
        }
    }
}

/// GPU-90, GPU-94: which way around the corners of a triangle go the GPU finds exactly, also of one that is hardly wider than a last
/// digit and that `near` cuts far beside the target. Here 16384 of them stand side by side, around a corner behind the camera.
#[test]
fn a_thin_triangle_that_goes_past_the_camera_is_there() {
    for [behind, from, wide] in [
        ["8.02", "-1.0", "0.25"],
        ["8.005", "-0.5", "0.25"],
        ["8.3", "-1.3", "0.01"],
    ] {
        let text = format!(
            "(defrecord V (pos Vec3) (color Color))
             (let [at (generate (pixels 128 128) (fn [p] (/ (float (+ p.px.x (* 128 p.px.y))) 16384.0))) c (rgba 0.5 0.25 0.0 1.0)
                   next (/ 1.0 16384.0)]
               (draw (mesh [(V :pos (vec3 1.0 0.0 0.0) :color c) (V :pos (vec3 0.0 0.0 0.0) :color c) (V :pos (vec3 0.0 1.0 0.0) :color c)])
                 :instances at :blend :add
                 :vertex (fn [v i] (with v :pos (if (> v.pos.x 0.5) (vec3 0.7 -0.7 {behind})
                                                 (vec3 (+ {from} (* {wide} (+ i (* v.pos.y next)))) -0.9 0.0))))))"
        );
        let program = Program {
            text: &text,
            size: Size::Of(64, 64),
        };
        for gpu in gpus() {
            let is_software = gpu.is_software();
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let drawn = compared.drawn;
            assert_eq!((drawn.with_corners, drawn.other), (1, 0), "{drawn:?}");
            assert!(!is_software || drawn.near_an_edge == 0, "{drawn:?}");
        }
    }
}

/// What the GPU draws for itself takes no more of the limits of the engine than before: a tile of the rectangle around a triangle
/// in which this covers nothing makes no steps, and the vertices of a mesh that the CPU computes count once.
#[test]
fn what_nobody_sees_and_what_is_there_already_does_not_count() {
    let thin = "(defrecord V (pos Vec2))
        (let [at (generate (pixels 190 1) (fn [p] (- p.uv.x 0.5)))
              a (draw (mesh [(V :pos (vec2 -1.0 -1.0)) (V :pos (vec2 1.0 1.0)) (V :pos (vec2 -1.0 -0.99))])
                  :instances at :blend :max :vertex (fn [v i] (with v :pos (+ v.pos (vec2 (* 0.02 i) 0.0))))
                  :fragment (fn [f i] (rgb (fold 0.0 (range 100) (fn [s n] (+ (* 0.5 s) (* 0.3 i)))) 0.2 0.1)))]
          (generate (rel 1.0) (fn [p] (* (texel a p.px) (fold 1.0 (range 1000) (fn [s n] (+ 0.1 (* s 0.5))))))))";
    let large = "(defrecord V (pos Vec2) (color Color))
        (let [at (generate (pixels 1 1) (fn [p] (vec2 0.1 0.2))) c (rgba 0.01 0.02 0.03 0.1)]
          (draw (mesh (for-each [k (range 270000)] (V :pos (vec2 (* 0.01 (float (mod k 7))) (* 0.01 (float (mod k 5)))) :color c)))
            :instances at :blend :add :vertex (fn [v i] (with v :pos (+ i (* (sin i.x) v.pos))))))";
    for (text, side) in [(thin, 512), (large, 64)] {
        let program = Program {
            text,
            size: Size::Of(side, side),
        };
        for gpu in gpus() {
            let outcome = run_on(&program, &Recording::ticks(1), &mut gpu.that_waits());
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        }
    }
}

/// ADR-0184 sentence 3: neither the instances nor the corners of their triangles come to the CPU, nor do they go up again: how many
/// they are makes no difference.
#[test]
fn what_travels_does_not_hang_on_the_number_of_triangles() {
    for gpu in gpus() {
        let mut gpu = gpu.that_waits();
        let few_and_many = [[8, 8], [160, 120]].map(|sides| {
            let text = of_a_raster(sides, "(+ i (* 0.05 v.pos))");
            let program = Program {
                text: &text,
                size: Size::Of(64, 40),
            };
            let before = gpu.travelled();
            let outcome = run_on(&program, &Recording::ticks(3), &mut gpu);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let after = gpu.travelled();
            (after.up - before.up, after.down - before.down)
        });
        let [few, many] = few_and_many;
        assert!(
            many.0 < few.0 + 1024 && many.1 < few.1 + 1024,
            "{few:?} {many:?}"
        );
    }
}

/// DRAW-35, DRAW-44, DRAW-47, DRAW-49, DRAW-72: which shape is the nearest one, how deep it is and what it has there.
#[test]
fn a_gpu_draws_what_is_nearest() {
    for Compared { drawn, .. } in compared(SCENES, |seed| Dice::new(seed).deep()) {
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
    }
}

/// DRAW-53: which probes a stroke covers the GPU says as the CPU does, also where one lies at its edge.
#[test]
fn a_probe_at_the_edge_of_a_stroke_lies_on_the_same_side() {
    for Compared { drawn, .. } in compared(SCENES, |seed| Dice::new(seed).rims()) {
        assert_eq!(drawn.near_an_edge, 0, "{drawn:?}");
    }
}

/// A font each of whose signs is a ring, wider than its field where the letter lies far behind in the alphabet.
#[derive(Debug)]
struct Rings;

/// A ring of four curves around the middle of its field, once around with its outer line and once back with its inner one.
fn ring(wide: f32) -> Outline {
    let around = |far: f32, is_back: bool| {
        let [x, y] = [50.0 * wide, 40.0];
        let mut corners = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
        if is_back {
            corners.reverse();
        }
        let at = |[a, b]: [f32; 2]| [x + a * far * wide, y + b * far];
        let parts = (0..4).map(|n| {
            let [from, to] = [corners[n], corners[(n + 1) % 4]];
            let between = [from[0] + to[0], from[1] + to[1]];
            Part::Quadratic([at(between), at(to)])
        });
        Contour {
            begin: at(corners[0]),
            parts: parts.collect(),
        }
    };
    Outline::new(vec![around(45.0, false), around(25.0, true)])
}

impl Typeface for Rings {
    fn number(&self) -> u64 {
        1
    }

    fn measures(&self) -> Measures {
        Measures {
            units: 100,
            above: 80,
            below: 20,
            next: 100,
        }
    }

    fn has(&self, _: &str) -> bool {
        true
    }

    fn joined(&self, run: &Run<'_>) -> Vec<Joined> {
        let signs = run.signs.iter().enumerate();
        let joined = signs.map(|(sign, text)| Joined {
            picture: text.chars().next().map_or(0, u32::from),
            sign,
            advance: 70,
            offset: [0; 2],
        });
        joined.collect()
    }

    fn missing(&self) -> (u32, i32) {
        (0, 70)
    }

    fn outline(&self, picture: u32) -> Arc<Outline> {
        let of = char::from_u32(picture).filter(|sign| !sign.is_whitespace());
        Arc::new(of.map_or_else(Outline::default, |_| {
            ring(0.6 + (picture % 32) as f32 / 40.0)
        }))
    }
}

/// LETTER-34 to LETTER-38, LETTER-42, LETTER-43, DRAW-47: a text has the same probes, the same depth and the same colour, with
/// the boxes of the test font and with the curves of another one.
#[test]
fn a_gpu_draws_texts() {
    for font in [None, Some(Face(Arc::new(Rings)))] {
        for Compared { drawn, .. } in
            compared_with(font.clone(), SCENES, |seed| Dice::new(seed).texts())
        {
            assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
        }
    }
}

/// GPU-94: between two triangles at one edge there is no gap, and no probe that both cover. With one colour for all of them
/// either would show, though every probe near an edge may lie on its other side.
#[test]
fn there_is_no_gap_at_a_common_edge() {
    for net in [Dice::closed_net, Dice::floor, Dice::level] {
        for Compared { drawn, .. } in compared(SCENES, |seed| net(&mut Dice::new(seed))) {
            assert_eq!(drawn.near_an_edge, 0, "{drawn:?}");
        }
    }
}

/// DRAW-58: of a shape that covers a whole tile something before it still shows where its last part there lets that through.
#[test]
fn what_shows_through_a_part_of_a_group_is_there() {
    for Compared { drawn, .. } in compared(SCENES, |seed| Dice::new(seed).groups()) {
        assert_eq!(drawn.near_an_edge, 0, "{drawn:?}");
    }
}

/// DRAW-47, DRAW-66, DRAW-72: in a scene so small that products of its places have too few digits the CPU draws the strokes, and
/// the GPU in any other one as the CPU does.
#[test]
fn strokes_that_are_too_small_the_cpu_draws() {
    for gpu in gpus() {
        let is_software = gpu.is_software();
        let mut compared = Compared::on(gpu);
        for seed in 1..=SCENES {
            let (text, [width, height]) = Dice::new(seed).tiny();
            let program = Program {
                text: &text,
                size: Size::Of(width, height),
            };
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let drawn = compared.drawn;
            assert_eq!(drawn.other, 0, "{seed}: {text}");
            assert!(!is_software || drawn.rounded == 0, "{seed}: {text}");
        }
        let drawn = compared.drawn;
        println!("{}", compared.counted());
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
        assert!(drawn.drawings > 50 && drawn.refused > 50, "{drawn:?}");
    }
}

/// DRAW-35: where the colour of a triangle needs a number that is none, or one that is too small to have all its digits, the
/// CPU draws.
#[test]
fn what_has_no_number_there_the_cpu_draws() {
    let (large, small, tiny) = (3e9, 1e-10, 3e-8);
    // Three corners, and `near` and `far` of a camera in the origin that looks along -z.
    let triangles = [
        // As seen from its first corner the other two lie in one place.
        [
            [-1e6, 7e5, -4.0],
            [-0.5, -0.5, -4.0],
            [-0.48, -0.52, -4.0],
            [0.01, 1e9, 0.0],
        ],
        // A floor up to the horizon, where the rays through the middle row go.
        [
            [-1e4, -1.0, 1e4],
            [1e4, -1.0, 1e4],
            [0.0, -1.0, -1e4],
            [0.1, 1e3, 0.0],
        ],
        [
            [-large, -large, -large],
            [large, -large, -large],
            [0.0, large, -large],
            [1.0, 1e11, 0.0],
        ],
        [
            [-small, -small, -small],
            [small, -small, -small],
            [0.0, small, -small],
            [1e-11, 1.0, 0.0],
        ],
        // Products of its sides have too few digits.
        [
            [-tiny, -tiny, -tiny],
            [tiny, -tiny, -tiny],
            [0.0, tiny, -tiny],
            [1e-9, 1.0, 0.0],
        ],
    ];
    let camera = |near: f64, far: f64| {
        format!(
            "(camera :eye (vec3 0.0 0.0 0.0) :target (vec3 0.0 0.0 -1.0) :up (vec3 0.0 1.0 0.0)
                     :fov 60.0 :near {near:.12} :far {far:.12})"
        )
    };
    let triangles = triangles.map(|[corners @ .., [near, far, _]]| {
        let corners = corners.map(|[x, y, z]| {
            format!("(V :pos (vec3 {x:.12} {y:.12} {z:.12}) :color (rgba 0.5 0.25 1.0 0.5))")
        });
        format!(
            "(defrecord V (pos Vec3) (color Color))
             (draw (mesh [{}]) :camera {})",
            corners.join(" "),
            camera(near, far)
        )
    });
    let texts = [
        "(text \"ab\" :color (rgba (exp 100.0) 0.0 0.0 0.5))".to_string(),
        // Its plane is as small as the last triangle.
        format!(
            "(let [b (draw-text [\"ab\"] :text (fn [s] (layout s :size 1.0)) :pose (fn [s] (pose :scale {tiny:.12})) :at (fn [s] (vec3 0.0 0.0 -1.0))
                               :depth true :camera {})] b.color)",
            camera(1e-9, 1.0)
        ),
    ];
    for text in triangles.into_iter().chain(texts) {
        let program = Program {
            text: &text,
            size: Size::Of(65, 65),
        };
        for gpu in gpus() {
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{text}: {outcome:?}"
            );
            assert_eq!(compared.drawn.drawings, 0, "{text}");
            assert_eq!(compared.drawn.refused, 1, "{text}");
        }
    }
}

/// A `:fragment` that reads a raster with a longer side than the shader finds a texel in: the CPU draws, as with a shader that
/// knows only shorter ones.
#[test]
fn from_a_raster_that_is_too_wide_the_cpu_draws() {
    for (wide, is_drawn) in [(1 << 23, true), ((1 << 23) + 1, false)] {
        let text = format!(
            "(defrecord V (pos Vec2) (color Color))
             (let [gray (rgb 0.5 0.5 0.5) wide (fill (pixels {wide} 1) 0.5)]
              (draw (mesh [(V :pos (vec2 -9.0 -9.0) :color gray) (V :pos (vec2 9.0 -9.0) :color gray) (V :pos (vec2 0.0 99.0) :color gray)])
               :fragment (fn [f i] (* f.color (sample wide (vec2 0.3 0.5))))))"
        );
        let program = Program {
            text: &text,
            size: Size::Of(40, 30),
        };
        for gpu in gpus() {
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            let drawn = compared.drawn;
            let count = [drawn.drawings, drawn.refused, drawn.other];
            assert_eq!(count, [is_drawn.into(), (!is_drawn).into(), 0], "{wide}");
        }
    }
}

/// A device, how often it has drawn, and how often it was not ready for it.
struct Counted {
    device: Opened,
    waits: bool,
    drawings: usize,
    not_yet: usize,
}

impl Counted {
    fn opened(waits: bool) -> Counted {
        Counted {
            device: open_telling(|_| {}).expect("there is a GPU"),
            waits,
            drawings: 0,
            not_yet: 0,
        }
    }
}

impl Device for Counted {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.device.texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.device.keep(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let drawn = loop {
            match self.device.draw(drawing) {
                Err(Refusal::NotYet) => self.not_yet += 1,
                given => break given?,
            }
            if !self.waits {
                return Err(Refusal::NotYet);
            }
            sleep(Duration::from_millis(5));
        };
        self.drawings += 1;
        let is_there = |of: &Computed| matches!(of, Computed::There(_));
        assert!(drawn.iter().all(is_there), "the texels stay there");
        Ok(drawn)
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.device.end_a_tick()
    }
}

/// GPU-09, DRAW-22: what is drawn stays on the GPU that the engine opens, where the next drawing and the next kernel read
/// it, as they read it on the CPU. No probe lies near an edge here, and each number has few enough digits for binary16, so
/// that no step rounds it.
#[test]
fn what_is_drawn_stays_there_for_the_next_one() {
    let scene = "
        (defrecord V (pos Vec2) (color Color))
        (defrecord S (curve (Curve Vec2)) (width Float) (color Color))
        (let [zeit (+ (prev zeit 0.0) 0.25)
              strich [(S :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0
                         :color (rgba 0.5 zeit 0.0 0.5))]
              flaeche (mesh [(V :pos (vec2 -9.0 -0.75) :color (rgba 0.0 0.25 0.5 0.5))
                             (V :pos (vec2 9.0 -0.75) :color (rgba 0.0 0.25 0.5 0.5))
                             (V :pos (vec2 0.0 99.0) :color (rgba 0.0 0.25 0.5 0.5))])
              grund (generate (rel 1.0) (fn [p] (rgba 0.25 0.5 zeit 0.5)))";
    let gives = [
        // Nothing at all, with a slot that nobody asks.
        "bild (draw-strokes (filter strich (fn [s] (> zeit 9.0))) :fragment (fn [s h] s.color) :into grund)]
           (generate (rel 1.0) (fn [p] (* 2.0 (texel bild p.px))))",
        // Into what a kernel gives, and into what was drawn.
        "bild (draw-strokes strich :into grund)] (generate (rel 1.0) (fn [p] (* 2.0 (texel bild p.px))))",
        "] (draw flaeche :into (draw-strokes strich :blend :add) :blend :max)",
        // Into the picture of the tick before.
        "bild (draw-strokes strich :into (* (prev bild grund) 0.5))] bild",
        "bild (draw-strokes strich :into (prev bild grund) :blend :replace)] (generate (rel 0.5) (fn [p] (texel bild p.px)))",
    ];
    for gives in gives {
        let text = format!("{scene}\n              {gives})");
        let program = Program {
            text: &text,
            size: Size::Of(8, 4),
        };
        let recording = Recording::ticks(3);
        let mut counted = Counted::opened(true);
        let with = run_on(&program, &recording, &mut counted);
        let without = run(&program, &recording);
        assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
        // By what is shown, so that 0.0 and -0.0 are two.
        assert_eq!(format!("{with:?}"), format!("{without:?}"), "{gives}");
        assert!(counted.drawings >= 3, "{gives}: {}", counted.drawings);
    }
}

/// A GPU, and how many of its drawings kept some tiles of the last picture.
struct Keeping {
    gpu: Gpu,
    parts: usize,
}

impl Device for Keeping {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.gpu.texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.gpu.keep(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let sheet = drawing.sheet().ok_or(Refusal::TooLarge)?;
        self.parts += usize::from(sheet.stay > 0);
        self.gpu.draw(drawing)
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.gpu.end_a_tick()
    }
}

/// INCR-06, GPU-09: where a GPU draws only a part of a picture and keeps the rest of the last one, to the bit the picture is
/// the one that it draws as a whole; and if it is made of software, that of the CPU.
#[test]
fn a_picture_of_which_a_part_is_drawn_is_the_whole_one() {
    for gpu in gpus() {
        let is_software = gpu.is_software();
        let mut keeping = Keeping { gpu, parts: 0 };
        for seed in 1..=SCENES {
            let mut drawn = |is_anew| {
                let (text, [width, height]) = Dice::new(seed).moving(is_anew);
                let program = Program {
                    text: &text,
                    size: Size::Of(width, height),
                };
                let recording = Recording::ticks(5);
                let before = keeping.parts;
                let outcome = run_on(&program, &recording, &mut keeping);
                assert!(
                    matches!(outcome, Outcome::Values { .. }),
                    "{outcome:?}\n{text}"
                );
                // What it is drawn into is another picture in each tick.
                assert!(!is_anew || keeping.parts == before, "{seed}: {text}");
                if is_software {
                    let anew = run_in_blocks(&program, &recording, Blocks::NONE);
                    assert!(outcome == anew, "{seed}, {width}x{height}: {text}");
                }
                (outcome, text)
            };
            let [(kept, text), (anew, _)] = [false, true].map(&mut drawn);
            assert!(kept == anew, "{seed}: {text}");
        }
        assert!(keeping.parts as u64 > SCENES, "{}", keeping.parts);
    }
}

/// GPU-09: while the shader of a drawing is not compiled yet, the CPU draws the same, and no tick waits for it.
#[test]
fn until_the_shader_is_there_the_cpu_draws() {
    let strokes = "(defrecord S (curve (Curve Vec2)) (width Float) (color Color))
               (draw-strokes [(S :curve (curve [(vec2 -3.0 -0.5) (vec2 -3.0 -0.5) (vec2 3.0 -0.5) (vec2 3.0 -0.5)]) :width 1.0
                                 :color (rgba 0.5 0.25 0.0 0.5))])";
    // It brings the corners of its triangles from the GPU for that.
    let crowd = of_a_raster([1, 1], "(+ i (* 9.0 v.pos))");
    let tick = Recording::ticks(1);
    for text in [strokes, &crowd] {
        let program = Program {
            text,
            size: Size::Of(8, 4),
        };
        let without = run(&program, &tick);
        assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
        let mut counted = Counted::opened(false);
        while counted.drawings == 0 {
            let with = run_on(&program, &tick, &mut counted);
            assert_eq!(with, without);
            sleep(Duration::from_millis(5));
        }
        assert!(counted.not_yet > 0);
        // A device that goes meanwhile ends its work first. It is asked for the corners, and then for the shapes.
        let mut other = Counted::opened(false);
        assert_eq!(run_on(&program, &tick, &mut other), without);
        let asked = if text == strokes { 1 } else { 2 };
        assert_eq!((other.not_yet, other.drawings), (asked, 0));
    }
    // What takes the CPU too long, waits for the shader.
    let long = Program {
        text: "(defrecord V (pos Vec2) (color Color))
               (draw (mesh [(V :pos (vec2 -9.0 -9.0) :color (rgb 0.5 0.5 0.5)) (V :pos (vec2 9.0 -9.0) :color (rgb 0.5 0.5 0.5))
                            (V :pos (vec2 0.0 99.0) :color (rgb 0.5 0.5 0.5))])
                 :fragment (fn [f i] (* f.color (fold 0.0 (range 20) (fn [sum n] (sin (+ sum f.pos.x)))))))",
        size: Size::Of(1920, 1080),
    };
    let mut other = Counted::opened(false);
    let outcome = run_on(&long, &tick, &mut other);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    assert_eq!((other.not_yet, other.drawings), (0, 1));
}
