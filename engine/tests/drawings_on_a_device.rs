//! Drawings where a device computes the rasters around them, and where it draws some of them itself (ADR-0184): the
//! picture is the one that comes out without a device. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;
#[path = "shared/drawings.rs"]
mod drawings;
#[path = "shared/scenes.rs"]
mod scenes;

use device::StepByStep;
use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kernel, Outside, Refusal, Slice};
use fugator::{Outcome, Program, Recording, Size, Texels, Value, run, run_on};
use scenes::Dice;

/// Without that the test below would say nothing.
#[test]
fn what_the_programs_draw_covers_something() {
    for shape in [
        "(draw drei)",
        "(draw-strokes striche)",
        "(text \"ab\" :size 0.5)",
    ] {
        let text = drawings::behind_the_scene(&format!("] {shape}"));
        let program = Program {
            text: &text,
            size: Size::Of(16, 9),
        };
        let Outcome::Values { ticks, .. } = run(&program, &Recording::ticks(3)) else {
            panic!("no values for {shape}");
        };
        for tick in ticks {
            let Some(Value::Raster {
                texels: Texels::Vector(parts),
                ..
            }) = tick.value
            else {
                panic!("no picture for {shape}");
            };
            let is_lit =
                |of: &Texels| matches!(of, Texels::Float(of) if of.iter().any(|&of| of > 0.0));
            assert!(parts.iter().any(is_lit), "{shape}");
        }
    }
}

/// DRAW-23, DRAW-26, DRAW-50, DRAW-91, LETTER-39, LETTER-43, GPU-09: what is drawn into and what a slot reads come from the device,
/// and a kernel reads what was drawn.
#[test]
fn a_drawing_beside_a_kernel_is_that_without_one() {
    for text in drawings::programs() {
        let program = Program {
            text: &text,
            size: Size::Of(16, 9),
        };
        let recording = Recording::ticks(3);
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        // By what is shown, so that 0.0 and -0.0 are two.
        assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
        assert!(!device.kernels.is_empty(), "{text}");
    }
}

/// A device that draws what the CPU would draw, and keeps what it was asked for.
#[derive(Default)]
struct Draws {
    kernels: StepByStep,
    /// For each drawing its sides, whether each texel has its own colour before, and how many tiles there are to compute;
    /// no tiles where the CPU says that a device cannot draw it.
    asked: Vec<([u32; 2], bool, Option<usize>)>,
}

impl Device for Draws {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.kernels.texels(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let sides = drawing.sides;
        let texels = (sides[0] * sides[1]) as usize;
        for before in drawing.before.iter().flatten() {
            assert!(matches!(before, Slice::Float(before) if before.len() == texels));
        }
        let sheet = drawing.sheet();
        let tiles = sheet.map(|sheet| sheet.tiles);
        self.asked.push((sides, drawing.before.is_some(), tiles));
        if tiles.is_none() {
            return Err(Refusal::TooLarge);
        }
        let parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        assert_eq!(parts.len(), 4);
        Ok(parts.into_iter().map(Computed::Here).collect())
    }
}

/// Runs it with a device that draws and without one, and gives what that was asked for.
fn asked(text: &str, size: Size, ticks: usize) -> Vec<([u32; 2], bool, Option<usize>)> {
    let program = Program { text, size };
    let recording = Recording::ticks(ticks);
    let mut device = Draws::default();
    let with = run_on(&program, &recording, &mut device);
    let without = run(&program, &recording);
    assert!(
        matches!(without, Outcome::Values { .. }),
        "{text}: {without:?}"
    );
    // By what is shown, so that 0.0 and -0.0 are two.
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
    device.asked
}

/// DRAW-22, DRAW-39, DRAW-43, DRAW-69: a device gets every drawing of triangles or strokes that have their own colours.
#[test]
fn a_device_draws_colours_onto_colours() {
    let scenes = (1..=80).map(|seed| Dice::new(seed).scene());
    let others = [Dice::closed_net, Dice::floor, Dice::level, Dice::groups];
    let others = others
        .into_iter()
        .flat_map(|of| (1..=5).map(move |seed| of(&mut Dice::new(seed))));
    for (text, sides) in scenes.chain(others) {
        let [width, height] = sides;
        let tiles = (width.div_ceil(8) * height.div_ceil(8)) as usize;
        let asked = asked(&text, Size::Of(width, height), 1);
        let is_onto_a_raster = text.contains(":into (generate");
        assert_eq!(asked, [(sides, is_onto_a_raster, Some(tiles))], "{text}");
    }
}

/// The CPU draws what no device can yet: a slot in the pixels, depths, letters, and a stroke whose colour changes.
#[test]
fn the_cpu_draws_the_rest() {
    let is_drawn = |text: &str| {
        let asked = asked(text, Size::Of(16, 9), 2);
        let is_drawn = asked.iter().any(|(_, _, tiles)| tiles.is_some());
        assert!(!is_drawn || asked.len() >= 2, "{text}");
        is_drawn
    };
    for gives in [
        "] (draw drei)",
        "] (draw drei :into grund)",
        "] (draw-strokes striche :blend :max)",
        // Into one field of a record; the others stay as they are.
        "] (draw drei :into lagen)",
        // Where the shapes are, the CPU computes.
        "] (draw drei :instances orte :vertex (fn [v o] (with v :pos (+ v.pos o))) :into grund)",
        "] (draw-strokes striche :width (fn [s] zeit) :offset (fn [s p u] (* 0.1 u)))",
        "spur (draw-strokes striche :into (* (prev spur grund) 0.75))] spur",
    ] {
        assert!(is_drawn(&drawings::behind_the_scene(gives)), "{gives}");
    }
    for gives in [
        "] (draw drei :fragment (fn [f i] (* f.color zeit)))",
        "] (draw drei :depth true)",
        "] (draw-strokes striche :fragment (fn [f s] s.color) :into grund)",
        "] (text \"ab\" :size 0.5 :into grund)",
        "] (hud grund \"a\")",
    ] {
        assert!(!is_drawn(&drawings::behind_the_scene(gives)), "{gives}");
    }
    let of_two_colors = "
        (defrecord V (pos Vec2) (color Color))
        (defrecord Strich (curve (Curve V)) (width Float))
        (let [a (V :pos (vec2 -1.0 0.0) :color (rgb 1.0 0.0 0.0)) b (V :pos (vec2 1.0 0.5) :color (rgb 0.0 1.0 0.0))]
          (draw-strokes [(Strich :curve (curve [a a b b]) :width 0.3)]))";
    assert!(!is_drawn(of_two_colors));
}
