//! What one types into the graph: the name of a node, or a value where it stands.

use egui::text::{CCursor, CCursorRange};
use egui::{FontId, Id, Key, Pos2, Rect, Response, TextEdit, Ui, Vec2};
use fugator::edit::Beside;
use fugator::graph::Field;
use fugator::graph::look::WRONG;

use super::{Brush, Drawn, Sheet, colour, point};

/// How large the letters are at least that one types, and how wide the field is for a name and for a value, in points.
const LETTERS: f32 = 13.0;
const FOR_A_NAME: f32 = 110.0;
const FOR_A_VALUE: f32 = 70.0;

/// How much of the lower edge of its node the field for a name leaves free, on the sheet, so that one gets at the pin there.
const FREE: f32 = 7.0;

/// What the line says where one wants to type anew what has no room in a field.
const LINES: &str = "this stands in several lines: it is typed in the text";

/// A piece of the text that one can type anew: what one has clicked on twice, or the name of a node that the tool has chosen
/// (ADR-0157 sentence 2).
pub(super) struct Typing {
    field: Field,
    typed: String,
    /// Whether what is typed can not stand there.
    is_wrong: bool,
    /// Whether the field was there already, so that one has it under the hand.
    is_there: bool,
}

/// What comes of the field.
pub(super) enum Typed {
    /// One goes on typing.
    Not,
    /// All stays as it is.
    Nothing,
    /// This is to stand there; one has pressed Enter, or gone somewhere else.
    Text { typed: String, is_entered: bool },
}

impl Typing {
    pub fn of(text: &str, field: Field) -> Typing {
        Typing {
            typed: text[field.range().clone()].to_string(),
            field,
            is_wrong: false,
            is_there: false,
        }
    }

    /// Whether nobody has seen the field yet.
    pub fn is_new(&self) -> bool {
        !self.is_there
    }

    /// Shows the field at this place of the window.
    fn shows(&mut self, text: &str, place: Rect, size: f32, ui: &mut Ui) -> Typed {
        let red = colour(WRONG);
        let id = Id::unique("what one types into a node");
        let mut field = TextEdit::singleline(&mut self.typed)
            .id(id)
            .font(FontId::monospace(size))
            .desired_width(place.width());
        if self.is_wrong {
            field = field.text_color(red);
        }
        let response: Response = ui.put(place, field);
        if response.changed() {
            self.is_wrong = self.field.types(text, &self.typed).is_err();
        }
        if !std::mem::replace(&mut self.is_there, true) {
            response.request_focus();
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            let all = [0, self.typed.chars().count()].map(CCursor::new);
            let all = CCursorRange::two(all[0], all[1]);
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), id);
            return Typed::Not;
        }
        // It counts as soon as one presses something else, so that the wire one draws next finds it in the text.
        let is_left = ui.input(|of| {
            let from = of.pointer.press_origin();
            let is_pressed = of.pointer.any_pressed() || of.pointer.any_down();
            is_pressed && from.is_some_and(|at| !place.contains(at))
        });
        if is_left {
            response.surrender_focus();
        } else if response.has_focus() {
            return Typed::Not;
        }
        let (is_out, is_entered) = ui
            .input(|of| [Key::Escape, Key::Enter].map(|key| of.key_pressed(key)))
            .into();
        let typed = self.typed.trim();
        let is_none = typed.is_empty() && !matches!(self.field, Field::Value(_));
        if is_out || is_none || typed == &text[self.field.range().clone()] {
            return Typed::Nothing;
        }
        let typed = typed.to_string();
        Typed::Text { typed, is_entered }
    }
}

impl Drawn {
    /// What one types anew where one clicks twice at this place of the sheet.
    pub(super) fn field_at(&self, at: Pos2) -> Option<Field> {
        let text = self.project.written();
        self.graph.field_at(&self.layout.seen, text, point(at))
    }

    /// Shows the field where that stands which one types anew, if it is there.
    pub(super) fn typed(&self, typing: &mut Typing, brush: &Brush, ui: &mut Ui) -> Typed {
        let (graph, seen) = (&self.graph, &self.layout.seen);
        let Some(room) = graph.room_of(seen, &typing.field) else {
            return Typed::Nothing;
        };
        let (scale, room) = (brush.view.scale, brush.rect(&room));
        let (size, wide) = match typing.field {
            Field::Value(_) => (scale * 13.0, FOR_A_VALUE),
            Field::Name(_) | Field::Everywhere(_) => (scale * 11.0, FOR_A_NAME),
        };
        let size = size.max(LETTERS);
        let height = size + 7.0;
        // The lower edge of a node that holds others, or a diagram, is far from its name.
        let is_small = |&node: &usize| !graph.nodes[node].region && !graph.nodes[node].is_open;
        let node = self.named_at(typing.field.range());
        let place = match node.filter(is_small) {
            Some(node) => {
                let node = brush.rect(&seen.boxes[node]);
                let y = node.max.y - height - (scale * FREE).max(4.0);
                let size = Vec2::new(node.width().max(FOR_A_NAME), height);
                Rect::from_min_size(Pos2::new(node.min.x, y), size)
            }
            None => {
                let y = room.center().y - height / 2.0;
                let size = Vec2::new(room.width().max(wide), height);
                Rect::from_min_size(Pos2::new(room.min.x, y), size)
            }
        };
        typing.shows(self.project.written(), place, size, ui)
    }
}

impl Sheet {
    /// A piece of the text gets a field in which one types it anew.
    pub(super) fn has_a_field(&mut self, field: Field) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        if drawn.version != self.written.version() {
            // In the text stands something else by now than one has clicked on.
            return;
        }
        let text = drawn.project.written();
        if text[field.range().clone()].contains('\n') {
            self.refused = Some(LINES.to_string());
            (self.chosen, self.part) = (None, None);
        } else {
            self.typing = Some(Typing::of(text, field));
        }
    }

    /// What one has typed goes into the text.
    pub(super) fn is_typed(&mut self, typed: Typed) {
        let (typed, is_entered) = match typed {
            Typed::Not => return,
            Typed::Nothing => {
                self.typing = None;
                return;
            }
            Typed::Text { typed, is_entered } => (typed, is_entered),
        };
        // What was refused before is another matter.
        self.refused = None;
        let (Some(mut typing), Some(Ok(drawn))) = (self.typing.take(), &self.drawn) else {
            return;
        };
        let change = typing.field.types(drawn.project.written(), &typed);
        let node = drawn.graph.node_of(&typing.field);
        let (change, beside) = match change {
            Ok((change, beside)) => (Ok(change), beside),
            Err(refusal) => (Err(refusal), Vec::new()),
        };
        let is_none = change.is_err();
        self.changes(change, node);
        if !beside.is_empty() && self.refused.is_none() {
            let beside: Vec<String> = beside.iter().map(Beside::to_string).collect();
            self.refused = Some(format!("{typed}: {}", beside.join("; ")));
            (self.chosen, self.part) = (None, None);
        }
        if is_none && is_entered {
            // One has it under the hand to type it again.
            typing.is_there = false;
            self.typing = Some(typing);
        }
    }
}
