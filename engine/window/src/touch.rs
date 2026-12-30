//! What a finger does on the picture of the window, as a `Touch` of the program hears it (DEVICE-32, DEVICE-33).

use egui::{Context, Pos2};
use fugator::touch::{Place, Touched};
use winit::event::{Touch, TouchPhase};

use crate::desk::Desk;

/// What this is for the program, whose picture is that of this output; none where it is for the window.
pub fn touched(of: &Touch, desk: &Desk, context: &Context, output: &str) -> Option<Touched> {
    let on_the_picture = |at: Pos2| {
        let at = at / context.pixels_per_point();
        Some((desk.on_the_picture(at)?, desk.is_picture(at, context)))
    };
    on(of, output, on_the_picture)
}

/// The same for any window with that picture: `on_the_picture` says where one of its pixels lies on the picture, and
/// whether the picture is what one sees there. A finger that has come down on the picture stays with the program until it
/// goes up.
pub fn on(
    of: &Touch,
    output: &str,
    on_the_picture: impl Fn(Pos2) -> Option<(Place, bool)>,
) -> Option<Touched> {
    let at = of.location.cast::<f32>();
    let at = egui::pos2(at.x, at.y);
    let finger = of.id;
    Some(match of.phase {
        TouchPhase::Started => Touched::Down {
            finger,
            output: output.to_string(),
            at: on_the_picture(at).filter(|(_, is_seen)| *is_seen)?.0,
        },
        TouchPhase::Moved => Touched::Moves {
            finger,
            at: on_the_picture(at)?.0,
        },
        // A finger that the system takes away does not hang.
        TouchPhase::Ended | TouchPhase::Cancelled => Touched::Up { finger },
    })
}
