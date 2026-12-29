//! What a GPU draws beside what the CPU draws (ADR-0184 sentence 3). What a drawing shows is not stated here (AGENTS.md
//! rule 30), only how far the two may lie apart: a probe near an edge may lie on its other side (GPU-90), and a colour may
//! have another last digit (AN-03). A GPU made of software gives each colour to the bit, as every step to it rounds alike.

#[path = "shared/gpus.rs"]
mod gpus;
#[path = "../../tests/shared/scenes.rs"]
mod scenes;

use fugator::command::Opened;
use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kept, Kernel, Outside, Refusal};
use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::{Compared, open_telling};
use gpus::gpus;
use scenes::Dice;

/// How many random programs each test draws.
const SCENES: u64 = 250;

/// Draws all of these on every GPU; the GPU leaves none to the CPU and gives no texel another colour that nothing explains,
/// and one made of software none with another last digit.
fn compared(scenes: impl Fn(u64) -> (String, [u32; 2])) -> Vec<Compared> {
    let gpus = gpus().into_iter().map(|gpu| {
        let is_software = gpu.is_software();
        let mut compared = Compared::on(gpu);
        for seed in 1..=SCENES {
            let (text, [width, height]) = scenes(seed);
            let program = Program {
                text: &text,
                size: Size::Of(width, height),
            };
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            let is_drawn = matches!(outcome, Outcome::Values { .. });
            assert!(is_drawn, "{seed}: {outcome:?}\n{text}");
            assert_eq!(compared.drawn.drawings as u64, seed, "{text}");
            assert_eq!(compared.drawn.other, 0, "{seed}, {width}x{height}: {text}");
        }
        println!("{}", compared.counted());
        assert!(!is_software || compared.drawn.rounded == 0);
        compared
    });
    gpus.collect()
}

/// GPU-90, DRAW-35, DRAW-40 to DRAW-43, DRAW-53, DRAW-58: only a texel with a probe near an edge can have another colour,
/// and few do.
#[test]
fn a_gpu_draws_what_the_cpu_draws() {
    for Compared { drawn, .. } in compared(|seed| Dice::new(seed).scene()) {
        assert!(drawn.near_an_edge * 1000 < drawn.texels, "{drawn:?}");
    }
}

/// GPU-94: between two triangles at one edge there is no gap, and no probe that both cover. With one colour for all of them
/// either would show, though every probe near an edge may lie on its other side.
#[test]
fn there_is_no_gap_at_a_common_edge() {
    for net in [Dice::closed_net, Dice::floor, Dice::level] {
        for Compared { drawn, .. } in compared(|seed| net(&mut Dice::new(seed))) {
            assert_eq!(drawn.near_an_edge, 0, "{drawn:?}");
        }
    }
}

/// DRAW-58: of a shape that covers a whole tile something before it still shows where its last part there lets that through.
#[test]
fn what_shows_through_a_part_of_a_group_is_there() {
    for Compared { drawn, .. } in compared(|seed| Dice::new(seed).groups()) {
        assert_eq!(drawn.near_an_edge, 0, "{drawn:?}");
    }
}

/// DRAW-35: where the colour of a triangle needs a number that is none, or one that is too small to have all its digits, the
/// CPU draws.
#[test]
fn what_has_no_number_there_the_cpu_draws() {
    let (large, small) = (3e9, 1e-10);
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
    ];
    for [corners @ .., [near, far, _]] in triangles {
        let corners = corners.map(|[x, y, z]| {
            format!("(V :pos (vec3 {x:.12} {y:.12} {z:.12}) :color (rgba 0.5 0.25 1.0 0.5))")
        });
        let text = format!(
            "(defrecord V (pos Vec3) (color Color))
             (draw (mesh [{}]) :camera (camera :eye (vec3 0.0 0.0 0.0) :target (vec3 0.0 0.0 -1.0) :up (vec3 0.0 1.0 0.0)
                                               :fov 60.0 :near {near:.12} :far {far:.12}))",
            corners.join(" ")
        );
        let program = Program {
            text: &text,
            size: Size::Of(65, 65),
        };
        for gpu in gpus() {
            let mut compared = Compared::on(gpu);
            let outcome = run_on(&program, &Recording::ticks(1), &mut compared);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            assert_eq!(compared.drawn.drawings, 0, "{text}");
            assert_eq!(compared.drawn.refused, 1, "{text}");
        }
    }
}

/// A device, and how often it has drawn.
struct Counted {
    device: Opened,
    drawings: usize,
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
        let drawn = self.device.draw(drawing)?;
        self.drawings += 1;
        let is_there = |of: &Computed| matches!(of, Computed::There(_));
        assert!(drawn.iter().all(is_there), "the texels stay there");
        Ok(drawn)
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
        let mut counted = Counted {
            device: open_telling(|_| {}).expect("there is a GPU"),
            drawings: 0,
        };
        let with = run_on(&program, &recording, &mut counted);
        let without = run(&program, &recording);
        assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
        // By what is shown, so that 0.0 and -0.0 are two.
        assert_eq!(format!("{with:?}"), format!("{without:?}"), "{gives}");
        assert!(counted.drawings >= 3, "{gives}: {}", counted.drawings);
    }
}
