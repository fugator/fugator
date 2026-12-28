//! The list below the cursor: the words with which the one goes on that somebody types (`fugator::graph::offers::words`).

use std::ops::Range;

use egui::{
    Area, Event, Frame, Id, Key, KeyboardShortcut, Label, Modifiers, Order, Rect, ScrollArea,
    Sense, Ui, Vec2,
};
use fugator::graph::offers::words::Word;

use crate::listed::{Line, all_of};

/// Show the words that can stand here, also where nothing is typed yet.
pub const ASKS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::Space);

/// How wide the list is, how high a line of it, and how many one sees at once.
const WIDTH: f32 = 380.0;
const LINE: f32 = 20.0;
const SEEN: usize = 8;

/// How many signs a word has at least that opens it by itself.
const LEAST: usize = 2;

/// A list that is open.
pub(super) struct List {
    /// Where the word stands that one types, and what it is.
    range: Range<usize>,
    typed: String,
    words: Vec<Word>,
    marked: usize,
    /// Whether one has moved in it, so that Enter takes a word and begins no line.
    is_entered: bool,
    /// How far it is scrolled.
    down: f32,
    is_seen: bool,
}

/// Where one clicks in the list.
pub(super) enum Picked {
    Word(usize),
    /// Beside its words, as on what stands below them.
    Beside,
}

/// The keys of the list.
const KEYS: [Key; 5] = [
    Key::Escape,
    Key::Tab,
    Key::Enter,
    Key::ArrowUp,
    Key::ArrowDown,
];

/// What a key means for the list.
pub(super) enum Heard {
    Closes,
    Takes(usize),
}

impl List {
    /// The list of these words for what stands in this place of the text, if there is anything to show.
    pub fn of(
        text: &str,
        (range, words): (Range<usize>, Vec<Word>),
        is_asked: bool,
    ) -> Option<List> {
        let typed = text[range.clone()].to_string();
        let is_long = typed.starts_with(':') || typed.chars().count() >= LEAST;
        // Of a word alone that one has typed already there is nothing to say but what it takes.
        let says = |of: &Word| of.word != typed || of.node.is_some();
        let is_one = (is_asked || is_long) && words.iter().any(says);
        is_one.then_some(List {
            range,
            typed,
            words,
            marked: 0,
            is_entered: false,
            down: 0.0,
            is_seen: false,
        })
    }

    /// Whether it still stands at the cursor of this text.
    pub fn is_of(&self, text: &str, at: Option<usize>) -> bool {
        at == Some(self.range.end) && text.get(self.range.clone()) == Some(&self.typed)
    }

    /// What the keys mean for it. The text does not get those then, but all others: also one that would change nothing here.
    pub fn hears(&mut self, ui: &Ui) -> Option<Heard> {
        // What else is pressed in the same moment changes the word, or leaves it.
        let is_another = |of: &Event| match of {
            Event::Key { key, pressed, .. } => *pressed && !KEYS.contains(key),
            of => matches!(
                of,
                Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_)
            ),
        };
        if !self.is_seen || ui.input(|input| input.events.iter().any(is_another)) {
            return None;
        }
        // Together with another key, as with Shift, they are for the text.
        let pressed = |wanted| {
            let is_it = |of: &Event| matches!(of, Event::Key { key, pressed: true, modifiers, .. } if *key == wanted && modifiers.is_none());
            ui.input_mut(|input| {
                let before = input.events.len();
                input.events.retain(|of| !is_it(of));
                input.events.len() < before
            })
        };
        if pressed(Key::Escape) {
            return Some(Heard::Closes);
        }
        let is_another = self.words[self.marked].word != self.typed;
        if is_another && (pressed(Key::Tab) || self.is_entered && pressed(Key::Enter)) {
            return Some(Heard::Takes(self.marked));
        }
        let last = self.words.len() - 1;
        if self.marked > 0 && pressed(Key::ArrowUp) {
            self.marked -= 1;
        } else if last > 0 && pressed(Key::ArrowDown) {
            self.marked = (self.marked + 1).min(last);
            self.is_entered = true;
        } else {
            return None;
        }
        let at = LINE * self.marked as f32;
        let least = at + LINE * (1.0 - SEEN as f32);
        self.down = self.down.max(least).min(at);
        None
    }

    /// Nobody sees it, as the word is out of sight.
    pub fn hides(&mut self) {
        self.is_seen = false;
    }

    pub fn is_seen(&self) -> bool {
        self.is_seen
    }

    /// The text with this word in the place of the one that is typed, and where that ends then.
    pub fn takes(&self, text: &str, word: usize) -> (String, usize) {
        let word = &self.words[word].word;
        let then = [&text[..self.range.start], word, &text[self.range.end..]].concat();
        (then, self.range.start + word.len())
    }

    /// The marked word, and all in their order.
    pub fn names(&self) -> (&str, Vec<&str>) {
        let all: Vec<&str> = self.words.iter().map(|of| of.word.as_str()).collect();
        (all[self.marked], all)
    }

    /// Where the word begins that one types.
    pub fn begins(&self) -> usize {
        self.range.start
    }

    /// Shows it below this place, or above it where there is no room, and says where one clicks in it.
    pub fn shows(&mut self, place: Rect, ui: &Ui) -> Option<Picked> {
        self.is_seen = true;
        let around = ui.ctx().content_rect();
        let marked = &self.words[self.marked];
        let node = marked.node.as_ref();
        let lines = self.words.len().min(SEEN) as f32;
        let area = Area::new(Id::unique("the list of words"))
            .order(Order::Foreground)
            .constrain_to(around);
        // What stands below the lines takes about three more.
        let is_below = place.bottom() + LINE * (lines + 3.0) < around.bottom();
        let area = match is_below {
            true => area.fixed_pos(place.left_bottom()),
            false => area
                .pivot(egui::Align2::LEFT_BOTTOM)
                .fixed_pos(place.left_top()),
        };
        let mut picked = None;
        let shown = area.show(ui.ctx(), |ui| {
            Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(WIDTH);
                ui.spacing_mut().item_spacing.y = 0.0;
                let area = ScrollArea::vertical()
                    .max_height(LINE * SEEN as f32)
                    .auto_shrink([false, true])
                    .vertical_scroll_offset(self.down);
                let area = area.show_rows(ui, LINE, self.words.len(), |ui, seen| {
                    for k in seen {
                        let size = Vec2::new(ui.available_width(), LINE);
                        let (at, of) = ui.allocate_exact_size(size, Sense::click());
                        let visuals = ui.visuals();
                        if k == self.marked {
                            ui.painter().rect_filled(at, 3.0, visuals.selection.bg_fill);
                        } else if of.hovered() {
                            ui.painter()
                                .rect_filled(at, 3.0, visuals.widgets.hovered.bg_fill);
                        }
                        line(&self.words[k]).paints(at, ui);
                        if of.clicked() {
                            picked = Some(k);
                        }
                    }
                });
                self.down = area.state.clamped_offset().y;
                if let Some(node) = node {
                    ui.separator();
                    ui.add(Label::new(all_of(node, ui)).truncate());
                    if !node.says.is_empty() {
                        ui.add(Label::new(&node.says).wrap());
                    }
                }
            });
        });
        let is_beside = || {
            let at = ui.input(|input| {
                input
                    .pointer
                    .any_click()
                    .then(|| input.pointer.interact_pos())
            });
            at.flatten()
                .is_some_and(|at| shown.response.rect.contains(at))
        };
        let beside = || is_beside().then_some(Picked::Beside);
        picked.map(Picked::Word).or_else(beside)
    }
}

/// What there is to say about a word in a line of the list.
fn line(of: &Word) -> Line<'_> {
    let node = of.node.iter();
    let inputs = node
        .flat_map(|of| &of.inputs)
        .filter(|of| !of.can_be_left_out);
    let input = of.input.iter();
    let right = match (&of.node, &of.input) {
        (Some(node), _) => node.gives.as_deref(),
        (_, Some(input)) => input.of.as_deref(),
        _ => None,
    };
    Line {
        name: &of.word,
        inputs: inputs
            .chain(input)
            .map(|of| (of.name.as_str(), false))
            .collect(),
        right: right.unwrap_or_default(),
    }
}
