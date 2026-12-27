//! The list from which one takes a new node (`fugator::graph::offers`).

use std::panic::catch_unwind;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Area, FontId, Frame, Id, Key, Modifiers, Order, Pos2, Rect, ScrollArea, Sense, TextEdit, Ui,
    Vec2,
};
use fugator::Size;
use fugator::graph::look::CHOSEN;
use fugator::graph::offers::{Offer, Spot};

use super::wire::Drags;
use super::{Drawn, PATIENCE, colour};

/// How wide the list is and how high at most, in points, and how high a line of it is.
const WIDTH: f32 = 380.0;
const HEIGHT: f32 = 300.0;
const LINE: f32 = 20.0;

/// How high the field above the lines is with what stands below them.
const AROUND: f32 = 70.0;

/// How large its letters are.
const LETTERS: f32 = 13.0;

/// A list that is open.
pub(super) struct List {
    pub spot: Spot,
    /// Where on the sheet one has opened it.
    pub at: Pos2,
    /// The wire that one has let go of there.
    pub loose: Option<Drags>,
    offers: Vec<Offer>,
    /// Where they come from, as long as it is not known what fits. Nobody looks for it any more when this is gone.
    coming: Option<(Receiver<Found>, Arc<()>)>,
    typed: String,
    /// Which of the lines Enter takes, of those that one sees by what is typed.
    marked: usize,
    /// How far it is scrolled.
    down: f32,
    /// Whether it was there already, so that one has the field under the hand.
    is_there: bool,
    /// Where the lines stand that are seen, each with the offer in it.
    seen: Vec<(usize, Rect)>,
}

/// What fits, or why nobody knows.
type Found = Result<Vec<Offer>, String>;

/// What comes of the list.
pub(super) enum Picked {
    /// One goes on looking.
    Not,
    /// It closes, for this reason if there is one.
    Nothing(Option<String>),
    Node(Offer),
}

/// A line of the list.
enum Line {
    Topic(usize),
    Node(usize),
}

impl List {
    /// Opens it at this place of the sheet. What fits there it says as soon as that is known.
    pub fn of(drawn: &Drawn, size: Size, spot: Spot, at: Pos2, loose: Option<Drags>) -> List {
        let (out, coming) = channel();
        let (graph, text) = (drawn.graph.clone(), drawn.project.text().to_string());
        let open = Arc::new(());
        let is_open = Arc::downgrade(&open);
        std::thread::spawn(move || {
            let is_wanted = || is_open.strong_count() > 0;
            let offers = catch_unwind(|| graph.offers_while(&text, size, spot, is_wanted));
            let offers = offers.map_err(|_| "what fits there cannot be found out".to_string());
            let _ = out.send(offers.and_then(|of| of.map_err(|refusal| refusal.to_string())));
        });
        List {
            spot,
            at,
            loose,
            offers: Vec::new(),
            coming: Some((coming, open)),
            typed: String::new(),
            marked: 0,
            down: 0.0,
            is_there: false,
            seen: Vec::new(),
        }
    }

    /// The names of the nodes that one sees by what is typed, in their order; none as long as it is not known what fits.
    pub fn names(&self) -> Option<Vec<&str>> {
        let found = found(&self.offers, &self.typed).into_iter();
        let is_known = self.coming.is_none();
        is_known.then(|| found.map(|k| self.offers[k].name.as_str()).collect())
    }

    /// Where the line of this node stands in the window, if one sees it.
    pub fn place_of(&self, name: &str) -> Option<Rect> {
        let mut seen = self.seen.iter();
        seen.find(|(k, _)| self.offers[*k].name == name)
            .map(|of| of.1)
    }

    /// Shows it with its upper left corner here, or as near as this area lets it.
    pub fn shows(&mut self, at: Pos2, place: Rect, ui: &mut Ui) -> Picked {
        if let Some((coming, _)) = &self.coming {
            match coming.try_recv() {
                Ok(Ok(offers)) => (self.offers, self.coming) = (offers, None),
                Ok(Err(why)) => return Picked::Nothing(Some(why)),
                Err(TryRecvError::Empty) => ui.ctx().request_repaint_after(PATIENCE),
                Err(TryRecvError::Disconnected) => return Picked::Nothing(None),
            }
        }
        // The field stays where it is when what one types leaves fewer lines.
        let lowest = (place.bottom() - HEIGHT - AROUND).max(place.top());
        let at = Pos2::new(at.x, at.y.min(lowest));
        let area = Area::new(Id::unique("the list of nodes")).order(Order::Foreground);
        let area = area.fixed_pos(at).constrain_to(place);
        let shown = area.show(ui.ctx(), |ui| {
            Frame::popup(ui.style()).show(ui, |ui| self.lines(ui)).inner
        });
        let beside = |at: Pos2| !shown.response.rect.contains(at);
        let is_beside = ui.input(|of| {
            let at = of.pointer.interact_pos();
            of.pointer.any_pressed() && at.is_some_and(beside)
        });
        // What has opened it was pressed beside it, too.
        let was_there = std::mem::replace(&mut self.is_there, true);
        match shown.inner {
            Picked::Not if was_there && is_beside => Picked::Nothing(None),
            picked => picked,
        }
    }

    fn lines(&mut self, ui: &mut Ui) -> Picked {
        ui.set_width(WIDTH);
        let pressed = |key| ui.input_mut(|of| of.consume_key(Modifiers::NONE, key));
        let [is_out, up, down] = [Key::Escape, Key::ArrowUp, Key::ArrowDown].map(pressed);
        if is_out {
            return Picked::Nothing(None);
        }
        let field = TextEdit::singleline(&mut self.typed)
            .id(Id::unique("the node that one looks for"))
            .font(FontId::proportional(LETTERS))
            .hint_text("search")
            .desired_width(f32::INFINITY);
        let field = ui.add(field);
        let is_entered = field.lost_focus() && ui.input(|of| of.key_pressed(Key::Enter));
        if !field.has_focus() && !is_entered {
            field.request_focus();
        }
        if field.changed() {
            (self.marked, self.down) = (0, 0.0);
        }
        let found = found(&self.offers, &self.typed);
        let last = found.len().saturating_sub(1);
        if up {
            self.marked = self.marked.saturating_sub(1);
        }
        if down {
            self.marked += 1;
        }
        self.marked = self.marked.min(last);
        let marked = found.get(self.marked).copied();
        if let Some(k) = marked.filter(|_| is_entered) {
            return Picked::Node(self.offers[k].clone());
        }
        let is_searched = !self.typed.trim().is_empty();
        let mut lines = Vec::new();
        let mut topic = "";
        for &k in &found {
            if !is_searched && topic != self.offers[k].topic {
                topic = &self.offers[k].topic;
                lines.push(Line::Topic(k));
            }
            lines.push(Line::Node(k));
        }
        if lines.is_empty() {
            let says = match self.coming {
                Some(_) => "…",
                None => "nothing fits here that is called so",
            };
            ui.weak(says);
            self.seen.clear();
            return Picked::Not;
        }
        if up || down {
            // The marked line is to be seen, and the topic over the first one, too.
            let is_it = |line: &Line| matches!(line, Line::Node(k) if Some(*k) == marked);
            let at = lines.iter().position(is_it).unwrap_or(0);
            let top = match self.marked {
                0 => 0.0,
                _ => LINE * at as f32,
            };
            let least = LINE * (at + 1) as f32 - HEIGHT;
            self.down = self.down.max(least).min(top);
        }
        let mut picked = None;
        self.seen.clear();
        ui.spacing_mut().item_spacing.y = 0.0;
        let area = ScrollArea::vertical().max_height(HEIGHT);
        let area = area.auto_shrink([false, true]);
        let area = area.vertical_scroll_offset(self.down);
        let area = area.show_rows(ui, LINE, lines.len(), |ui, seen| {
            for line in &lines[seen] {
                let size = Vec2::new(ui.available_width(), LINE);
                let (at, line_response) = ui.allocate_exact_size(size, Sense::click());
                match *line {
                    Line::Topic(k) => {
                        let topic = &self.offers[k].topic;
                        let colour = ui.visuals().weak_text_color();
                        let font = FontId::proportional(LETTERS - 1.0);
                        let at = at.left_bottom() - Vec2::new(0.0, 2.0);
                        ui.painter()
                            .text(at, egui::Align2::LEFT_BOTTOM, topic, font, colour);
                    }
                    Line::Node(k) => {
                        self.seen.push((k, at));
                        let visuals = ui.visuals();
                        if Some(k) == marked {
                            ui.painter().rect_filled(at, 3.0, visuals.selection.bg_fill);
                        } else if line_response.hovered() {
                            ui.painter()
                                .rect_filled(at, 3.0, visuals.widgets.hovered.bg_fill);
                        }
                        written(&self.offers[k], is_searched, at, ui);
                        let says = &self.offers[k].says;
                        if line_response.clicked() {
                            picked = Some(k);
                        } else if !says.is_empty() {
                            line_response.on_hover_text(says);
                        }
                    }
                }
            }
        });
        self.down = area.state.clamped_offset().y;
        // What stands below belongs to the marked line.
        if let Some(k) = marked {
            let of = &self.offers[k];
            ui.separator();
            ui.add(egui::Label::new(full(of, ui)).truncate());
            if !of.says.is_empty() {
                ui.add(egui::Label::new(&of.says).wrap());
            }
        }
        match picked {
            Some(k) => Picked::Node(self.offers[k].clone()),
            None => Picked::Not,
        }
    }
}

/// The nodes in which each word stands that is typed, by their numbers: first the one that is called so, then those whose
/// name begins so, then those that have it in their name, and last those that have it in their topic or comment.
fn found(offers: &[Offer], typed: &str) -> Vec<usize> {
    let typed = typed.to_lowercase();
    let typed = typed.trim();
    if typed.is_empty() {
        return (0..offers.len()).collect();
    }
    let rank = |of: &Offer| {
        let name = of.name.to_lowercase();
        // Behind the prefix of a module stands the name that one looks for.
        let own = name.rsplit('/').next().unwrap_or(&name);
        let around = format!("{} {}", of.topic, of.says).to_lowercase();
        let has = |word: &str| name.contains(word) || around.contains(word);
        let has_all = typed.split_whitespace().all(has);
        match () {
            _ if name == typed || own == typed => Some(0),
            _ if name.starts_with(typed) || own.starts_with(typed) => Some(1),
            _ if name.contains(typed) => Some(2),
            _ => has_all.then_some(3),
        }
    };
    let ranks = offers
        .iter()
        .zip(0..)
        .filter_map(|(of, k)| Some((rank(of)?, k)));
    let mut ranks: Vec<(i32, usize)> = ranks.collect();
    ranks.sort();
    ranks.into_iter().map(|(_, k)| k).collect()
}

/// A line of the list: the name, what it takes and what it gives.
fn written(of: &Offer, with_topic: bool, at: Rect, ui: &Ui) {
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
    line.append(&of.name, 0.0, format(FontId::monospace(LETTERS), strong));
    for (k, input) in of.inputs.iter().enumerate() {
        let is_the_one = of.wire == Some(k);
        if input.can_be_left_out && !is_the_one {
            continue;
        }
        let colour = if is_the_one { colour(CHOSEN) } else { weak };
        line.append(&input.name, 7.0, format(small.clone(), colour));
    }
    let right = match with_topic {
        true => of.topic.clone(),
        false => of.gives.clone().unwrap_or_default(),
    };
    let right = ui.painter().layout_no_wrap(right, small, weak);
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

/// All that there is to say about a node in a line: its inputs with their types, and the type of what it gives.
fn full(of: &Offer, ui: &Ui) -> LayoutJob {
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
        put(
            &name,
            if of.wire == Some(k) {
                colour(CHOSEN)
            } else {
                strong
            },
        );
        if let Some(of) = &input.of {
            put(&format!(" {of}"), weak);
        }
    }
    if let Some(gives) = &of.gives {
        put(&format!("  →  {gives}"), weak);
    }
    line
}
