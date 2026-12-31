//! What the mouse draws on the picture of the window, as a `Pen` of the program hears it (SRC-26, SRC-30).

use egui::{Context, Pos2};
use fugator::pen::Drawn;
use winit::event::{ElementState, MouseButton, WindowEvent};

use crate::desk::Desk;

/// The mouse, as far as it draws: with its left button, from where that goes down on the picture until it goes up, wherever
/// that is.
#[derive(Debug, Default)]
pub struct Brush {
    /// Where it is in the window; nowhere before it has moved there.
    at: Option<Pos2>,
    draws: bool,
}

impl Brush {
    /// What this is for the program; none where it is for the window alone. Where nothing is drawn, as while another GPU is
    /// looked for, there is no context, and a stroke can only end.
    pub fn drawn(
        &mut self,
        event: &WindowEvent,
        desk: &Desk,
        context: Option<&Context>,
    ) -> Option<Drawn> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let at = position.cast::<f32>();
                let at = egui::pos2(at.x, at.y) / context?.pixels_per_point();
                self.at = Some(at);
                let place = desk.on_the_picture(at).filter(|_| self.draws)?;
                Some(Drawn::Moves(place))
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let at = self
                    .at
                    .filter(|&at| context.is_some_and(|context| desk.is_picture(at, context)))?;
                let place = desk.on_the_picture(at)?;
                self.draws = true;
                Some(Drawn::Down(place))
            }
            // Where another window takes the mouse away, nobody hears that the button goes up.
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            }
            | WindowEvent::Focused(false) => std::mem::take(&mut self.draws).then_some(Drawn::Up),
            _ => None,
        }
    }
}
