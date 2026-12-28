//! What a finger does on the picture of the window, as a `Touch` of the program hears it (DEVICE-32, DEVICE-33).

use egui::Context;
use fugator::touch::Touched;
use winit::event::{Touch, TouchPhase};

use crate::desk::Desk;

/// What this is for the program, whose picture is that of this output; none where it is for the window. A finger that has
/// come down on the picture stays with the program until it goes up.
pub fn touched(of: &Touch, desk: &Desk, context: &Context, output: &str) -> Option<Touched> {
    let at = of.location.cast::<f32>();
    let at = egui::pos2(at.x, at.y) / context.pixels_per_point();
    let finger = of.id;
    Some(match of.phase {
        TouchPhase::Started => Touched::Down {
            finger,
            output: output.to_string(),
            at: desk
                .on_the_picture(at)
                .filter(|_| desk.is_picture(at, context))?,
        },
        TouchPhase::Moved => Touched::Moves {
            finger,
            at: desk.on_the_picture(at)?,
        },
        // A finger that the system takes away does not hang.
        TouchPhase::Ended | TouchPhase::Cancelled => Touched::Up { finger },
    })
}
