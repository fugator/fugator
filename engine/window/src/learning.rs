//! Beside a Control stands which control of a MIDI device moves it (CUE-39). One clicks there and turns another one, and
//! that is what moves it from now on.

use egui::{Align, Button, Key, Layout, Ui};
use fugator::command::State;
use fugator::learn::Heard;
use fugator::movable::Control;

/// What stands beside a Control that nothing of a MIDI device moves.
pub const NOTHING: &str = "MIDI";

/// What stands there while it waits for one that is turned.
pub const WAITS: &str = "turn a control of a MIDI device";

/// What takes it off again.
pub const OFF: &str = "\u{d7}";

/// What one has said with the mouse or on a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Learned {
    /// The name of the Control.
    pub control: String,
    /// The number of what moves it from now on; none for nothing.
    pub number: Option<u8>,
}

/// The Control that gets one now, and what there is to say about it.
#[derive(Default)]
pub struct Learning {
    waits: Option<Waits>,
    /// Whether that was to be seen in this frame.
    is_seen: bool,
    /// The Control that has got one last with its number, and what is to be said about that.
    said: Option<(String, u8, String)>,
}

struct Waits {
    control: String,
    /// The devices that are heard; none before that is known.
    stands: Option<State>,
}

impl Learning {
    /// The Control for which it waits that one is turned.
    pub fn waits(&self) -> Option<&str> {
        Some(&self.waits.as_ref()?.control)
    }

    /// It waits no more.
    pub fn ceases(&mut self) {
        self.waits = None;
    }

    /// Hears what comes from the devices, and gives what one has said with it.
    pub fn hears(&mut self, heard: Heard) -> Option<Learned> {
        // What was still on its way when it has stopped waiting is for nobody.
        let waits = self.waits.as_mut()?;
        match heard {
            Heard::Stands(state) => {
                waits.stands = Some(state);
                None
            }
            Heard::Turned(number) => Some(Learned {
                control: self.waits.take()?.control,
                number: Some(number),
            }),
        }
    }

    /// Says this about a Control as long as the one with this number moves it, until one clicks there again.
    pub fn says(&mut self, control: String, number: u8, what: String) {
        self.said = Some((control, number, what));
    }

    /// A frame begins. It waits only as long as one sees that.
    pub fn begins(&mut self) {
        self.is_seen = false;
    }

    /// The frame has ended.
    pub fn ends(&mut self) {
        if !self.is_seen {
            self.waits = None;
        }
    }

    /// Stands in the line of a Control, at its right end. Gives what one says with a click.
    pub fn shows(&mut self, control: &Control, ui: &mut Ui) -> Option<Learned> {
        let numbers = control.turned_by.as_ref()?;
        let is_it = |of: &Waits| of.control == control.name;
        let mut waits = self.waits.as_ref().is_some_and(is_it);
        let mut learned = None;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if waits {
                self.is_seen = true;
                // Where there is no room it does not lie over the name.
                let button = Button::selectable(true, WAITS).small().truncate();
                let is_clicked = ui.add(button).clicked();
                if is_clicked || ui.input_mut(|of| of.consume_key(Default::default(), Key::Escape))
                {
                    self.waits = None;
                    waits = false;
                }
                return;
            }
            let numbers: Vec<String> = numbers.iter().map(u8::to_string).collect();
            if !numbers.is_empty() {
                let off = ui.add(Button::new(OFF).small());
                if off
                    .on_hover_text("no MIDI device moves it any more")
                    .clicked()
                {
                    self.said = None;
                    learned = Some(Learned {
                        control: control.name.clone(),
                        number: None,
                    });
                }
            }
            let says = [&[NOTHING.to_string()][..], &[numbers.join(", ")]].concat();
            let button = ui.add(Button::new(says.join(" ").trim_end()).small());
            let button = button.on_hover_text(
                "click here, then turn a control of a MIDI device: it moves this from then on",
            );
            if button.clicked() {
                (self.said, self.is_seen) = (None, true);
                self.waits = Some(Waits {
                    control: control.name.clone(),
                    stands: None,
                });
                ui.ctx().request_repaint();
            }
        });
        learned
    }

    /// Stands below that line, if there is something to say about this Control.
    pub fn explains(&self, control: &Control, ui: &mut Ui) {
        if let Some(waits) = self.waits.as_ref().filter(|of| of.control == control.name) {
            match &waits.stands {
                None | Some(State::Closed) => ui.weak("looks for MIDI devices"),
                Some(State::Open(which)) => ui.weak(format!("hears {which}")),
                Some(State::Gone(why)) => ui.colored_label(ui.visuals().warn_fg_color, why),
            };
        }
        let numbers = control.turned_by.as_deref().unwrap_or_default();
        let is_so = |(of, number, _): &&(String, u8, String)| {
            *of == control.name && numbers.contains(number)
        };
        if let Some((_, _, says)) = self.said.as_ref().filter(is_so) {
            ui.weak(says);
        }
    }
}
