//! What one copies in the graph and puts in again, near the hand or beside what it was copied from.

use egui::{Event, Key, Modifiers, Pos2, Rect, Ui, Vec2};
use fugator::edit::Clip;
use fugator::graph::Kind;

use super::{Drawn, Sheet, on_the_sheet};

/// How far what one puts in stays away from what lies there, and how far it goes to look for another place, on the sheet.
const APART: f32 = 24.0;

/// How often it looks for another place before it lies over something.
const TIMES: usize = 200;

/// Nodes that one has copied.
pub(super) struct Copied {
    clip: Clip,
    /// What the clipboard of the computer got at the same time, which ends lines as it wants.
    text: String,
    /// For each of them its box as it lay, from the middle of the upper edge of all; none for what stands on the sheet.
    lay: Vec<Option<Rect>>,
}

/// What one asks for with a key of the clipboard.
pub(super) enum Clipped {
    Copy,
    Cut,
    Paste(String),
    /// A copy is to lie beside at once.
    Beside,
}

impl Clipped {
    /// The one for which one has pressed the key, which nothing else hears then.
    pub fn of(ui: &Ui) -> Option<Clipped> {
        ui.input_mut(|input| {
            let is_one = |event: &Event| match event {
                Event::Copy => Some(Clipped::Copy),
                Event::Cut => Some(Clipped::Cut),
                Event::Paste(text) => Some(Clipped::Paste(text.clone())),
                _ => None,
            };
            if let Some(at) = input.events.iter().position(|of| is_one(of).is_some()) {
                return is_one(&input.events.remove(at));
            }
            let is_beside = input.consume_key(Modifiers::COMMAND, Key::D);
            is_beside.then_some(Clipped::Beside)
        })
    }
}

impl Drawn {
    /// The region into which goes what one puts in at this place of the sheet: the innermost there that has a body, or else
    /// `main`.
    fn region_at(&self, at: Pos2) -> Option<usize> {
        let nodes = &self.graph.nodes;
        let is_there = |&node: &usize| on_the_sheet(&self.layout.seen.boxes[node]).contains(at);
        // What lies in a region stands behind it in the list.
        let inner = (0..nodes.len()).rev().find(is_there);
        self.region_around(inner)
    }

    /// The innermost region around a node, itself among them, that has a body, or else `main`.
    fn region_around(&self, node: Option<usize>) -> Option<usize> {
        let nodes = &self.graph.nodes;
        let mut around = std::iter::successors(node, |&of| nodes[of].parent);
        let region = around.find(|&of| nodes[of].region && self.graph.has_a_body(of));
        region.or_else(|| nodes.iter().position(|of| of.kind == Kind::Main))
    }

    /// What stands on the sheet nearest to a place, and says there into which file goes what one puts in beside it.
    fn form_at(&self, at: Pos2) -> Option<usize> {
        let far =
            |&node: &usize| on_the_sheet(&self.layout.seen.boxes[node]).distance_sq_to_pos(at);
        let forms =
            (0..self.graph.nodes.len()).filter(|&node| self.graph.nodes[node].parent.is_none());
        forms.min_by(|one, other| far(one).total_cmp(&far(other)))
    }

    fn copied(&self, nodes: &[usize]) -> Result<Copied, String> {
        let text = self.project.written();
        let (clip, order) = (self.graph.copy(text, nodes)).map_err(|why| why.to_string())?;
        let place = |&node: &usize| on_the_sheet(&self.layout.seen.boxes[node]);
        let is_inner = |node: &&usize| self.graph.nodes[**node].parent.is_some();
        let all = order.iter().filter(is_inner).map(place);
        let all = all.reduce(Rect::union).unwrap_or(Rect::NOTHING);
        let lay = order.iter().map(|node| {
            let own = place(node).translate(-all.center_top().to_vec2());
            is_inner(&node).then_some(own)
        });
        Ok(Copied {
            text: clip.text().replace("\r\n", "\n"),
            lay: lay.collect(),
            clip,
        })
    }

    /// Where these lie free in a region, near this place or right there.
    fn free_for(&self, lay: &[Option<Rect>], region: usize, at: Pos2) -> Pos2 {
        let boxes = self.layout.seen.boxes.iter().zip(&self.graph.nodes);
        let boxes = boxes.filter(|(_, of)| of.parent == Some(region));
        let boxes: Vec<Rect> = boxes.map(|(of, _)| on_the_sheet(of)).collect();
        let is_free = |at: &Pos2| {
            let mut own = lay.iter().flatten().map(|of| of.translate(at.to_vec2()));
            own.all(|own| {
                !boxes
                    .iter()
                    .any(|of| of.expand(APART / 4.0).intersects(own))
            })
        };
        let steps = (0..TIMES).map(|k| at + Vec2::splat(k as f32 * APART));
        steps.into_iter().find(is_free).unwrap_or(at)
    }
}

impl Sheet {
    /// Copies the nodes that are chosen, also for other programs, and says whether there is one.
    pub(super) fn copies(&mut self, ui: &Ui) -> bool {
        let (Some(nodes), Some(Ok(drawn))) = (self.goes(), &self.drawn) else {
            return false;
        };
        match drawn.copied(nodes) {
            Ok(copied) => {
                ui.ctx().copy_text(copied.text.clone());
                self.copied = Some(copied);
                true
            }
            Err(why) => {
                self.refused = Some(why);
                false
            }
        }
    }

    /// Whether there is something to put in.
    pub(super) fn has_copied(&self) -> bool {
        self.copied.is_some()
    }

    /// Puts in what one has copied last, at this place of the sheet or, where the hand is elsewhere, in the middle of what one
    /// sees.
    pub(super) fn pastes(&mut self, at: Option<Pos2>) {
        let middle = || {
            let (view, place) = (self.view?, self.place?);
            Some(((place.size() / 2.0 - view.at) / view.scale).to_pos2())
        };
        let at = at.or_else(middle);
        let (Some(at), Some(Ok(drawn))) = (at, &self.drawn) else {
            return;
        };
        if let Some(copied) = self.copied.take() {
            let region = match copied.clip.has_nodes() {
                true => drawn.region_at(at),
                false => drawn.form_at(at),
            };
            self.puts_copies(&copied, region, at);
            self.copied = Some(copied);
        }
    }

    /// Puts a copy of what is chosen beside it. What one has copied before stays that.
    pub(super) fn doubles(&mut self) {
        let (Some(nodes), Some(Ok(drawn))) = (self.goes(), &self.drawn) else {
            return;
        };
        let copied = match drawn.copied(nodes) {
            Ok(copied) => copied,
            Err(why) => {
                self.refused = Some(why);
                return;
            }
        };
        let is_inner = |node: &&usize| drawn.graph.nodes[**node].parent.is_some();
        let inner = nodes.iter().find(is_inner).copied();
        // What stands on the sheet goes into its own file.
        let region = match inner {
            Some(node) => drawn.region_around(drawn.graph.nodes[node].parent),
            None => nodes.first().copied(),
        };
        let place = |&node: &usize| on_the_sheet(&drawn.layout.seen.boxes[node]);
        let all = nodes.iter().filter(is_inner).map(place);
        let all = all.reduce(Rect::union).unwrap_or(Rect::ZERO);
        let at = all.center_top() + Vec2::new(all.width() + APART, 0.0);
        self.puts_copies(&copied, region, at);
    }

    /// Puts copies into a region, so that the middle of the upper edge of all lies there, or near there where that is free.
    fn puts_copies(&mut self, copied: &Copied, region: Option<usize>, at: Pos2) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        // A gesture is one in the graph of the text.
        if drawn.version != self.written.version() {
            return;
        }
        if region.is_none() && copied.clip.has_nodes() {
            self.refused = Some(NOWHERE.to_string());
            return;
        }
        let change = (drawn.graph).paste(drawn.project.written(), region, &copied.clip);
        let puts = region.map(|region| {
            let at = drawn.free_for(&copied.lay, region, at);
            let lay = copied.lay.iter().enumerate();
            let lay = lay.filter_map(|(k, of)| Some((k, at + of.as_ref()?.center_top().to_vec2())));
            (region, lay.collect())
        });
        self.changes_with(change, None, puts, None);
    }

    /// Does what one has asked for with a key of the clipboard, where the hand is at this place of the sheet.
    pub(super) fn is_clipped(&mut self, clipped: Clipped, at: Option<Pos2>, ui: &Ui) {
        match clipped {
            Clipped::Copy => {
                self.copies(ui);
            }
            Clipped::Cut => {
                if self.copies(ui) {
                    self.deletes(false);
                }
            }
            Clipped::Paste(text) => match &self.copied {
                Some(copied) if copied.text == text.replace("\r\n", "\n") => self.pastes(at),
                _ => self.refused = Some(ELSEWHERE.to_string()),
            },
            Clipped::Beside => self.doubles(),
        }
    }
}

/// What the line says where nothing can go in.
const NOWHERE: &str = "this program has no body into which a node could go";
const ELSEWHERE: &str = "what one has copied last is no node of the graph: it goes into the text";
