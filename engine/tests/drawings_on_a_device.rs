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
use fugator::kernel::{Computed, Device, Given, Kernel, Kind, Outside, Refusal};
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
    asked: Vec<Asked>,
}

/// What a drawing asks a device for.
#[derive(Debug, PartialEq)]
struct Asked {
    sides: [u32; 2],
    /// Whether rasters say what each texel holds before.
    has_rasters: bool,
    /// How many tiles there are to compute; none where the CPU says that a device cannot draw it.
    tiles: Option<usize>,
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
        let fields = drawing.fields.iter();
        let kinds = fields.flat_map(|field| vec![field.kind(); field.parts()]);
        let depths = drawing.has_depths().then_some(Kind::Float);
        let kinds: Vec<Kind> = kinds.chain(depths).collect();
        let texels = (sides[0] * sides[1]) as usize;
        let has_rasters = !drawing.before.is_empty();
        if has_rasters {
            let before = drawing.before.iter();
            let before: Vec<_> = before.map(|of| (of.kind(), of.len())).collect();
            let due: Vec<_> = kinds.iter().map(|&kind| (kind, texels)).collect();
            assert_eq!(before, due);
        }
        let tiles = drawing.sheet().map(|sheet| sheet.tiles);
        self.asked.push(Asked {
            sides,
            has_rasters,
            tiles,
        });
        if tiles.is_none() {
            return Err(Refusal::TooLarge);
        }
        let parts = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        assert_eq!(parts.iter().map(kind).collect::<Vec<_>>(), kinds);
        Ok(parts.into_iter().map(Computed::Here).collect())
    }
}

fn kind(texels: &Texels) -> Kind {
    match texels {
        Texels::Int(_) => Kind::Int,
        Texels::Float(_) => Kind::Float,
        Texels::Bool(_) => Kind::Bool,
        _ => panic!("a part is a number or a Bool"),
    }
}

/// Runs it with a device that draws and without one, and gives what that was asked for.
fn asked(text: &str, size: Size, ticks: usize) -> Vec<Asked> {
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

/// DRAW-22, DRAW-34, DRAW-39, DRAW-43, DRAW-44, DRAW-47, DRAW-65, DRAW-69, DRAW-91: a device gets every drawing of triangles
/// or strokes, with the values of the shapes or of a slot, onto one field or several, with depths and without.
#[test]
fn a_device_draws_triangles_and_strokes() {
    let scenes = (1..=160).map(|seed| Dice::new(seed).scene());
    let scenes = scenes.chain((1..=40).map(|seed| Dice::new(seed).colors()));
    let others = [Dice::closed_net, Dice::floor, Dice::level, Dice::groups];
    let others = others
        .into_iter()
        .flat_map(|of| (1..=5).map(move |seed| of(&mut Dice::new(seed))));
    for (text, sides) in scenes.chain(others) {
        let [width, height] = sides;
        let tiles = (width.div_ceil(8) * height.div_ceil(8)) as usize;
        let due = |has_rasters| Asked {
            sides,
            has_rasters,
            tiles: Some(tiles),
        };
        let due = match text.split_once(":into (") {
            None => vec![due(false)],
            Some((_, of)) if of.starts_with("generate") => vec![due(true)],
            // Onto another drawing with depths.
            Some(_) => vec![due(false), due(true)],
        };
        assert_eq!(asked(&text, Size::Of(width, height), 1), due, "{text}");
    }
}

/// The CPU draws what no device can yet: letters.
#[test]
fn the_cpu_draws_letters() {
    let is_drawn = |text: &str| {
        let asked = asked(text, Size::Of(16, 9), 2);
        let is_drawn = asked.iter().any(|asked| asked.tiles.is_some());
        assert!(!is_drawn || asked.len() >= 2, "{text}");
        is_drawn
    };
    for gives in [
        "] (draw drei)",
        "] (draw drei :into grund)",
        "] (draw-strokes striche :blend :max)",
        "] (draw drei :fragment (fn [f i] (* f.color zeit)))",
        "] (draw drei :depth true)",
        "] (draw drei :fragment (fn [f i] (Lage :color f.color :tiefe zeit :wo f.pos)))",
        "] (draw-strokes striche :fragment (fn [f s] s.color) :into grund)",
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
        "] (text \"ab\" :size 0.5 :into grund)",
        "] (hud grund \"a\")",
    ] {
        assert!(!is_drawn(&drawings::behind_the_scene(gives)), "{gives}");
    }
}
