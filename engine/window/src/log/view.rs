//! The rows of the log as one sees them, and the line above with which one chooses among them.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, ScrollArea, Sense, TextEdit, Ui};

use super::{Kind, Log, Place, Row};

/// How large its letters are.
const LETTERS: f32 = 12.0;

/// How high a row is.
const HEIGHT: f32 = 18.0;

/// How wide the time stands, and behind it the source.
const TIME: f32 = 66.0;
const SOURCE: f32 = 110.0;

/// How wide the field for the words is.
const WORDS: f32 = 160.0;

/// What stands in it as long as it is empty.
const SOUGHT: &str = "find, or -without";

/// Which rows one wants to see.
#[derive(Default)]
pub(super) struct Filter {
    /// Of these kinds; of each one where none is chosen.
    kinds: Vec<Kind>,
    source: Option<String>,
    /// With all of these words in it, and none of those behind a `-`.
    words: String,
}

impl Filter {
    fn is_empty(&self) -> bool {
        self.kinds.is_empty() && self.source.is_none() && self.words.trim().is_empty()
    }

    /// The places of the rows that one wants to see, in their order.
    fn sees<'r>(&self, rows: impl Iterator<Item = &'r Row>) -> Vec<usize> {
        let words = self.words.to_lowercase();
        // A number such as -1.5 is something one can look for.
        let without = |word: &str| {
            let word = word.strip_prefix('-')?;
            let is_a_word = !word.starts_with(|c: char| c.is_ascii_digit() || c == '.');
            is_a_word.then(|| word.to_string())
        };
        let (mut with, mut none) = (Vec::new(), Vec::new());
        for word in words.split_whitespace() {
            match without(word) {
                Some(word) if word.is_empty() => {}
                Some(word) => none.push(word),
                None => with.push(word),
            }
        }
        let is_seen = |row: &Row| {
            let said = &row.said;
            if !self.kinds.is_empty() && !self.kinds.contains(&said.kind)
                || self.source.as_ref().is_some_and(|of| *of != said.source)
            {
                return false;
            }
            if with.is_empty() && none.is_empty() {
                return true;
            }
            let text = format!("{} {}", said.source, said.says).to_lowercase();
            with.iter().all(|of| text.contains(of)) && !none.iter().any(|of| text.contains(of))
        };
        let rows = rows.enumerate().filter(|(_, row)| is_seen(row));
        rows.map(|(k, _)| k).collect()
    }
}

impl Kind {
    fn colour(self, ui: &Ui) -> Color32 {
        let visuals = ui.visuals();
        match self {
            Kind::Error => visuals.error_fg_color,
            Kind::Hint => visuals.warn_fg_color,
            Kind::Program => visuals.strong_text_color(),
            Kind::Device | Kind::Line => visuals.text_color(),
            Kind::Effect => visuals.weak_text_color(),
        }
    }
}

impl Log {
    /// Shows the rows that one wants to see, the newest below, and gives the line of the program to which one wants to go.
    pub fn show(&mut self, ui: &mut Ui) -> Option<Place> {
        let margin = egui::Frame::central_panel(ui.style());
        margin
            .show(ui, |ui| {
                self.chooses(ui);
                ui.separator();
                let seen = match self.filter.is_empty() {
                    true => None,
                    false => Some(self.filter.sees(self.rows.iter())),
                };
                let count = seen.as_ref().map_or(self.rows.len(), Vec::len);
                if count == 0 {
                    ui.weak(match self.rows.is_empty() {
                        true => "nothing was told yet",
                        false => "nothing of that was told",
                    });
                    return None;
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                let (mut goes, mut source) = (None, None);
                let rows = ScrollArea::vertical().auto_shrink(false);
                // The newest stays in sight until one goes up.
                rows.stick_to_bottom(true)
                    .show_rows(ui, HEIGHT, count, |ui, range| {
                        for k in range {
                            let k = seen.as_ref().map_or(k, |seen| seen[k]);
                            if let Some(row) = self.rows.get(k) {
                                match self.shows(row, ui) {
                                    Some(Pressed::Source) => source = Some(row.said.source.clone()),
                                    Some(Pressed::Row) => goes = row.said.at.clone(),
                                    None => {}
                                }
                            }
                        }
                    });
                if source.is_some() {
                    // A second click on it takes it back.
                    let is_it = self.filter.source == source;
                    self.filter.source = source.filter(|_| !is_it);
                }
                goes
            })
            .inner
    }

    /// The line with which one chooses.
    fn chooses(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for kind in Kind::ALL {
                let title = format!("{} {}", kind.title(), self.counts[kind as usize]);
                let is_chosen = self.filter.kinds.contains(&kind);
                if ui.selectable_label(is_chosen, title).clicked() {
                    match is_chosen {
                        true => self.filter.kinds.retain(|of| *of != kind),
                        false => self.filter.kinds.push(kind),
                    }
                }
            }
            let chosen = self.filter.source.as_deref().unwrap_or("from everywhere");
            let sources = egui::ComboBox::from_id_salt("where it comes from")
                .width(SOURCE)
                .selected_text(chosen);
            sources.show_ui(ui, |ui| {
                let mut sources: Vec<&str> = self.rows.iter().map(|of| &*of.said.source).collect();
                sources.sort_unstable();
                sources.dedup();
                ui.selectable_value(&mut self.filter.source, None, "from everywhere");
                for of in sources {
                    ui.selectable_value(&mut self.filter.source, Some(of.to_string()), of);
                }
            });
            let words = TextEdit::singleline(&mut self.filter.words)
                .id(Id::unique("what one looks for in the log"))
                .hint_text(SOUGHT)
                .desired_width(WORDS);
            ui.add(words);
            if !self.filter.is_empty() && ui.button("show all").clicked() {
                self.filter = Filter::default();
            }
            if !self.rows.is_empty() && ui.button("empty").clicked() {
                self.is_emptied();
            }
        });
    }

    /// Shows a row, and says what of it was pressed.
    fn shows(&self, row: &Row, ui: &mut Ui) -> Option<Pressed> {
        let (place, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), HEIGHT), Sense::hover());
        let id = Id::unique(("a row of the log", row.number));
        let source = Rect::from_min_size(
            place.min + egui::vec2(TIME, 0.0),
            egui::vec2(SOURCE, HEIGHT),
        );
        let leads = row.said.at.is_some();
        let sense = if leads {
            Sense::click()
        } else {
            Sense::hover()
        };
        let whole = ui.interact(place, id, sense);
        // It lies over the row, so a click there is for it.
        let from = ui.interact(source, id.with("source"), Sense::click());
        if whole.contains_pointer() {
            let hovered = ui.visuals().faint_bg_color;
            ui.painter().rect_filled(place, 2.0, hovered);
        }
        let (weak, colour) = (ui.visuals().weak_text_color(), row.said.kind.colour(ui));
        let font = FontId::monospace(LETTERS);
        let middle = place.center().y;
        let (time, moment) = self.when(row.moment);
        let paint = ui.painter().with_clip_rect(place.intersect(ui.clip_rect()));
        let left = Pos2::new(place.left() + 2.0, middle);
        paint.text(left, Align2::LEFT_CENTER, time, font.clone(), weak);
        let mut right = place.right() - 4.0;
        if row.times > 1 {
            let times = format!("×{}", row.times);
            let at = Pos2::new(right, middle);
            let times = paint.text(at, Align2::RIGHT_CENTER, times, font.clone(), weak);
            right = times.left() - 6.0;
        }
        let write = |text: &str, from: f32, to: f32, color| {
            let format = TextFormat {
                font_id: font.clone(),
                color,
                ..TextFormat::default()
            };
            let mut line = LayoutJob::single_section(text.to_string(), format);
            line.wrap = TextWrapping::truncate_at_width((to - from).max(1.0));
            let line = paint.layout_job(line);
            let at = Pos2::new(from, middle - line.size().y / 2.0);
            paint.galley(at, line, color);
        };
        write(&row.said.source, source.left(), source.right() - 8.0, weak);
        write(&row.said.says, source.right(), right, colour);
        let source = from
            .on_hover_text(format!("{}: only what comes from here", row.said.source))
            .on_hover_cursor(CursorIcon::PointingHand);
        let whole = whole.on_hover_ui(|ui| {
            ui.label(&row.said.says);
            let mut when = format!("{moment}, tick {}", row.tick);
            if row.times > 1 {
                let (_, until) = self.when(row.until);
                when += &format!("; the last of {} at {until}", row.times);
            }
            ui.weak(when);
        });
        let whole = match leads {
            true => whole.on_hover_cursor(CursorIcon::PointingHand),
            false => whole,
        };
        match (source.clicked(), whole.clicked()) {
            (true, _) => Some(Pressed::Source),
            (_, true) => Some(Pressed::Row),
            _ => None,
        }
    }

    /// The time of the day, and all that the clocks of the computer show then; nothing until they have said it.
    fn when(&self, moment: std::time::SystemTime) -> (String, String) {
        let shows = self.clocks.get().map(|of| of.show(moment));
        let shows = shows.unwrap_or_default();
        let time = shows.split_once(' ').map_or("", |(_, time)| time);
        (time.to_string(), shows)
    }
}

enum Pressed {
    Source,
    Row,
}
