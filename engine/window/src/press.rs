//! Two buttons for a show: one that acts as soon as it is pressed, and one that acts only once it was held for a while,
//! so that no wrong grip does what it does.

use egui::{Button, Color32, Rect, Response, Sense, Ui};

/// How long one holds a button that a single click is not to press, in seconds.
pub const HELD: f64 = 0.8;

/// Shows a button and says whether it was pressed just now: when the finger goes down, not when it comes up again. Its
/// place in the window tells it from others, whatever stands on it.
pub(crate) fn at_once(button: Button<'_>, ui: &mut Ui) -> bool {
    let shown = ui.add(button);
    let is_down = shown.is_pointer_button_down_on();
    let was_down = ui.data_mut(|of| {
        let was = of.get_temp_mut_or_default::<bool>(shown.id);
        std::mem::replace(was, is_down)
    });
    // It goes down and comes up between two frames where these are slow, and a key presses it without a finger.
    !was_down && (is_down || shown.clicked())
}

/// A button that one has to hold.
#[derive(Default)]
pub(crate) struct Hold {
    since: Since,
}

#[derive(Clone, Copy, Default)]
enum Since {
    #[default]
    Free,
    /// It is held since then, in seconds.
    Held(f64),
    /// It has acted, and is to be let go of first.
    Done,
}

impl Hold {
    /// Shows it, filled as far as its time is over, and says once that it is.
    pub(crate) fn show(&mut self, button: Button<'_>, ui: &mut Ui) -> bool {
        // A finger that has pressed another button in the same place, and is still down, does not hold this one.
        let shown = ui.push_id("held", |ui| ui.add(button.sense(Sense::click_and_drag())));
        let shown = shown.inner;
        let now = ui.input(|of| of.time);
        if !(shown.is_pointer_button_down_on() && shown.contains_pointer()) {
            self.since = Since::Free;
            return false;
        }
        let since = match self.since {
            Since::Free => now,
            Since::Held(since) => since,
            Since::Done => return false,
        };
        self.since = Since::Held(since);
        let part = ((now - since) / HELD) as f32;
        fills(&shown, part, ui);
        ui.ctx().request_repaint();
        let is_over = now - since >= HELD;
        if is_over {
            self.since = Since::Done;
        }
        is_over
    }
}

/// Fills this part of it from the left.
fn fills(shown: &Response, part: f32, ui: &Ui) {
    let mut filled: Rect = shown.rect;
    filled.set_width(shown.rect.width() * part.min(1.0));
    let light = Color32::from_white_alpha(60);
    ui.painter().rect_filled(filled, 2.0, light);
}
