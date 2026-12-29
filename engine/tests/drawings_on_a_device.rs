//! What a drawing covers the CPU computes, also where a device computes the rasters around it: the picture is the one that
//! comes out without a device. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;
#[path = "shared/drawings.rs"]
mod drawings;

use device::StepByStep;
use fugator::{Outcome, Program, Recording, Size, Texels, Value, run, run_on};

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
