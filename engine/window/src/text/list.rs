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

    /// What the keys mean for it. The text does not get those then, but all others: also one that would change nothing here,
    /// and all that comes behind one that is for the text, as that changes the word, or leaves it.
    pub fn hears(&mut self, ui: &Ui) -> Option<Heard> {
        if !self.is_seen {
            return None;
        }
        let mut heard = None;
        let mut is_first = true;
        ui.input_mut(|input| {
            input.events.retain(|of| {
                let is_its = match of {
                    _ if !is_first => return true,
                    // Together with another key, as with Shift, they are for the text.
                    Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => modifiers.is_none() && self.means(*key, &mut heard),
                    Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) => false,
                    _ => return true,
                };
                is_first = is_its && heard.is_none();
                !is_its
            });
        });
        heard
    }

    /// Whether this key is for the list, which goes up and down by it, or else says what is heard.
    fn means(&mut self, key: Key, heard: &mut Option<Heard>) -> bool {
        let is_another = self.words[self.marked].word != self.typed;
        let last = self.words.len() - 1;
        match key {
            Key::Escape => *heard = Some(Heard::Closes),
            Key::Tab if is_another => *heard = Some(Heard::Takes(self.marked)),
            Key::Enter if is_another && self.is_entered => {
                *heard = Some(Heard::Takes(self.marked));
            }
            Key::ArrowUp if self.marked > 0 => self.marked -= 1,
            Key::ArrowDown if last > 0 => {
                self.marked = (self.marked + 1).min(last);
                self.is_entered = true;
            }
            _ => return false,
        }
        let at = LINE * self.marked as f32;
        let least = at + LINE * (1.0 - SEEN as f32);
        self.down = self.down.max(least).min(at);
        true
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
