//! How a node stands in a list from which one takes it.

use egui::text::{LayoutJob, TextFormat};
use egui::{FontId, Label, Pos2, Rect, Ui};
use fugator::graph::look::CHOSEN;
use fugator::graph::offers::Offer;

use crate::sheet::colour;
use crate::texts::{of_a_node, plain, written};

/// How large its letters are.
pub const LETTERS: f32 = 13.0;

/// A line of a list.
pub struct Line<'l> {
    pub name: &'l str,
    /// What it takes, and whether that is the one input that gets the wire.
    pub inputs: Vec<(&'l str, bool)>,
    /// What stands at its right end.
    pub right: &'l str,
}

impl Line<'_> {
    /// Writes it in this place.
    pub fn paints(&self, at: Rect, ui: &Ui) {
        let (strong, weak) = (
            ui.visuals().strong_text_color(),
            ui.visuals().weak_text_color(),
        );
        let mut line = LayoutJob::default();
        let format = |font, color| TextFormat {
            font_id: font,
            color,
            ..TextFormat::default()
        };
        let small = FontId::proportional(LETTERS - 1.0);
        line.append(self.name, 0.0, format(FontId::monospace(LETTERS), strong));
        for (input, is_the_one) in &self.inputs {
            let colour = if *is_the_one { colour(CHOSEN) } else { weak };
            line.append(input, 7.0, format(small.clone(), colour));
        }
        let right = ui
            .painter()
            .layout_no_wrap(self.right.to_string(), small, weak);
        let left = ui.painter().layout_job(line);
        let end = at.right() - right.size().x - 4.0;
        let middle = |height: f32| at.center().y - height / 2.0;
        let room = Rect::from_min_max(at.min, Pos2::new(end - 6.0, at.max.y));
        let begin = Pos2::new(at.left() + 6.0, middle(left.size().y));
        ui.painter()
            .with_clip_rect(room.intersect(ui.clip_rect()))
            .galley(begin, left, strong);
        ui.painter()
            .galley(Pos2::new(end, middle(right.size().y)), right, weak);
    }
}

/// Says in the list what the node does: the comment above its definition, or of one of the library what the vault explains.
pub fn explains(of: &Offer, ui: &mut Ui) {
    let colour = ui.visuals().text_color();
    if !of.is_of_the_library() {
        if !of.says.is_empty() {
            ui.add(Label::new(&of.says).wrap());
        }
    } else if let Some(words) = of_a_node(&of.name) {
        ui.add(Label::new(written(&words.says, LETTERS, colour)).wrap());
        ui.add_space(3.0);
        ui.add(Label::new(written(&words.more, LETTERS - 1.0, colour)).wrap());
    }
}

/// What it does, without an example.
pub fn does(of: &Offer) -> String {
    match of_a_node(&of.name) {
        Some(words) if of.is_of_the_library() => plain(&words.says),
        _ => of.says.clone(),
    }
}

/// All that there is to say about a node in a line: its inputs with their types, and the type of what it gives.
pub fn all_of(of: &Offer, ui: &Ui) -> LayoutJob {
    let (strong, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
    let mut line = LayoutJob::default();
    let font = FontId::monospace(LETTERS - 1.0);
    let mut put = |text: &str, color| {
        let format = TextFormat {
            font_id: font.clone(),
            color,
            ..TextFormat::default()
        };
        line.append(text, 0.0, format);
    };
    put(&of.name, strong);
    for (k, input) in of.inputs.iter().enumerate() {
        let word = input.word.as_ref().map(|word| format!("{word} "));
        let name = format!(" {}{}", word.unwrap_or_default(), input.name);
        let is_the_one = of.wire == Some(k);
        put(&name, if is_the_one { colour(CHOSEN) } else { strong });
        if let Some(of) = &input.of {
            put(&format!(" {of}"), weak);
        }
    }
    if let Some(gives) = &of.gives {
        put(&format!("  →  {gives}"), weak);
    }
    line
}
