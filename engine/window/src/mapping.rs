//! Projection mapping by hand: the picture of the program, the wall as the projector lights it, and on both the same
//! surfaces. One drags their corners, in the picture around the part that a surface takes, on the wall to where it goes.
//! That is kept beside the program and changes nothing in it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use egui::containers::menu::{MenuButton, MenuConfig};
use egui::{
    Align, Color32, CursorIcon, DragValue, EventFilter, Frame, Id, Key, Layout, Modifiers,
    PopupCloseBehavior, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextEdit, Ui, Vec2,
};
use fugator::mapping::{Beam, CELLS, CURVES, Mapping, Point, Side, Surface};

use crate::paint::PICTURE;
use crate::thrown::{Thrown, colour, on};

/// What stands on the buttons of the mapping.
pub const NEW: &str = "+ surface";
pub const UNDO: &str = "undo";
pub const GONE: &str = "delete";
pub const FRONT: &str = "to the front";
pub const TURNS: &str = "turn";
pub const MIRRORS: &str = "mirror";
pub const FLAT: &str = "flat";
pub const GRID: &str = "test grid on the wall";
pub const REPLACES: &str = "replace it";
pub const SOFT: &str = "soft edge";
pub const BESIDE: &str = "side by side";
pub const SOFTENS: &str = "soft where they overlap";

/// What stands above its two sides.
const PROGRAM: &str = "the picture";
const WALL: &str = "the wall";

/// What stands below everything as long as the wall shows no picture.
pub const MEASURES: &str = "the wall shows the test grid of the mapping, not the picture";

/// How near the mouse has to come to a point.
const NEAR: f32 = 9.0;
/// How near a point has to come to one of another surface to go there. With Alt it stays where the mouse is.
const MEETS: f32 = 7.0;
/// How large a point is.
const POINT: f32 = 4.5;
/// What one sees around the picture on each side, as a part of it.
const AROUND: f64 = 0.08;
/// By how much two projectors overlap at first, in hundredths.
const OVERLAP: f64 = 15.0;
/// How often one can go back.
const BEFORE: usize = 200;
/// After how many seconds it is tried again to write the file: another program may have it open.
const AGAIN: f64 = 2.0;

/// What one has chosen: a surface by its number, and maybe one of its points on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chosen {
    surface: usize,
    point: Option<(Side, usize)>,
}

/// What one drags.
struct Drags {
    side: Side,
    /// From the mouse to the point; of a whole surface, where the mouse took it.
    from: Point,
    /// The surfaces as they were before.
    before: Vec<Surface>,
    /// What was seen of this side as it began, so that this does not move under the hand.
    seen: Rect,
}

/// The projectors that there are beside what one sees.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wall {
    /// What can be thrown: every output, and those that several projectors throw once for each. One chooses among them.
    pub beams: Vec<Beam>,
    /// Those that projectors throw of the same output, in their order, each with the size of its screen.
    pub shared: Vec<(Beam, [u32; 2])>,
}

/// Whose surfaces changed at once, and what they were before.
type Step = Vec<(String, Vec<Surface>)>;

/// Whether something of this output changed in it.
fn changes(step: &Step, output: Option<&String>) -> bool {
    step.iter().any(|(of, _)| Some(of) == output)
}

/// The mapping of the program that performs, and what one does to it.
#[derive(Default)]
pub struct Mapper {
    file: Option<PathBuf>,
    mapping: Mapping,
    /// What stands in the file.
    kept: Mapping,
    /// Why nobody can read the file. As long as that is so, nothing is written there: it may hold a mapping that took
    /// hours.
    unread: Option<String>,
    /// Whether one has said that such a file may go.
    replaces: bool,
    /// Why it was not written, and when that is tried again.
    refused: Option<(String, f64)>,
    /// The output whose picture one sees, by the name of its [`Beam`]; none before the program gave one.
    output: Option<String>,
    /// What one can go back to, step by step.
    before: Vec<Step>,
    chosen: Option<Chosen>,
    drags: Option<Drags>,
    /// What the arrows moved last, so that one goes back over all their steps at once.
    nudged: Option<Chosen>,
    /// The surface as it was before one began to change the numbers of its grid. What lies between its first grid and its
    /// last one takes nothing of how it is bent.
    divides: Option<(usize, Surface)>,
    /// The surface whose soft sides one changes. All that one does with a number until one lets go of it is one step.
    softens: Option<usize>,
    /// By how much projectors side by side are to overlap, in hundredths, where one has said that.
    overlap: Option<f64>,
    /// Whether one has pressed a button and goes on with the keys.
    is_pressed: bool,
    /// Whether the window has shown the area since it was last asked to keep it.
    is_seen: bool,
    has_a_grid: bool,
    thrown: Thrown,
    /// What was thrown last by the others, by the names of their beams, and of which surfaces.
    others: RefCell<BTreeMap<String, (Vec<Surface>, Thrown)>>,
}

impl Mapper {
    /// The mapping of the program that performs from now on is kept in this file. It is read at once: a projector can
    /// show the first picture before the desk hears that the program has begun.
    pub fn keeps_in(&mut self, file: PathBuf) {
        self.file = Some(file);
        self.begins();
    }

    /// This program begins, with the mapping that its file says. What could not be written yet stays.
    pub fn begins(&mut self) {
        self.lets_go();
        let read = self.file.as_deref().map(Mapping::of);
        if self.mapping != self.kept && (self.unread.is_none() || matches!(read, Some(Err(_)))) {
            return;
        }
        let (mapping, unread) = match read {
            Some(Ok(mapping)) => (mapping, None),
            Some(Err(problem)) => (Mapping::default(), Some(problem)),
            None => (Mapping::default(), None),
        };
        *self = Mapper {
            file: self.file.take(),
            kept: mapping.clone(),
            mapping,
            unread,
            output: self.output.take(),
            has_a_grid: self.has_a_grid,
            overlap: self.overlap,
            ..Mapper::default()
        };
        self.is_changed();
    }

    /// The picture is that of this output. While there is none, as where a program begins again, the last one is still to be
    /// seen, and so it is thrown as before.
    pub fn is_of(&mut self, output: Option<String>) {
        if output.is_some() && self.output != output {
            self.lets_go();
            self.output = output;
            (self.chosen, self.nudged, self.divides) = (None, None, None);
            self.softens = None;
            self.is_changed();
        }
    }

    /// Why what one has done is not in the file.
    pub fn problem(&self) -> Option<&str> {
        self.refused.as_ref().map(|(problem, _)| problem.as_str())
    }

    /// What a projector throws of what one sees.
    pub fn thrown(&self) -> &Thrown {
        &self.thrown
    }

    /// What this one throws.
    pub fn throws(&self, beam: &Beam) -> Thrown {
        let name = beam.to_string();
        if self.output.as_ref() == Some(&name) {
            return self.thrown.clone();
        }
        let surfaces = self.mapping.surfaces(&name);
        let mut others = self.others.borrow_mut();
        if let Some((before, thrown)) = others.get(&name)
            && before == surfaces
            && thrown.has_a_grid() == self.has_a_grid
        {
            return thrown.clone();
        }
        let thrown = Thrown::of(&name, surfaces, self.has_a_grid, None);
        others.insert(name, (surfaces.to_vec(), thrown.clone()));
        thrown
    }

    /// The mapping as it is now.
    pub fn mapping(&self) -> &Mapping {
        &self.mapping
    }

    fn surfaces(&self) -> &[Surface] {
        let output = self.output.as_ref();
        output.map_or(&[], |output| self.mapping.surfaces(output))
    }

    fn is_changed(&mut self) {
        let surface = |of: Chosen| Some((self.surfaces().get(of.surface)?, of.point));
        let held = self.chosen.and_then(surface);
        let held = held.and_then(|(surface, point)| match point? {
            (Side::Wall, k) => surface.points(Side::Wall).get(k).copied(),
            (Side::Picture, _) => None,
        });
        let name = self.output.as_deref().unwrap_or_default();
        self.thrown = Thrown::of(name, self.surfaces(), self.has_a_grid, held);
    }

    fn chooses(&mut self, chosen: Option<Chosen>) {
        if self.chosen != chosen {
            (self.chosen, self.nudged, self.softens) = (chosen, None, None);
            self.is_changed();
        }
    }

    /// Changes the surfaces of the output that one sees.
    fn change<T>(&mut self, change: impl FnOnce(&mut Vec<Surface>) -> T) -> Option<T> {
        let given = self.mapping.change(self.output.as_ref()?, change);
        self.is_changed();
        Some(given)
    }

    /// The same as one step, over which one can go back.
    fn steps<T>(&mut self, change: impl FnOnce(&mut Vec<Surface>) -> T) -> Option<T> {
        let before = self.surfaces().to_vec();
        let given = self.change(change);
        self.nudged = None;
        self.can_go_back_to(before);
        given
    }

    fn can_go_back_to(&mut self, before: Vec<Surface>) {
        if let Some(output) = self.output.clone() {
            self.remembers(vec![(output, before)]);
        }
    }

    fn remembers(&mut self, mut step: Step) {
        step.retain(|(output, before)| before != self.mapping.surfaces(output));
        if !step.is_empty() {
            if self.before.len() == BEFORE {
                self.before.remove(0);
            }
            self.before.push(step);
        }
    }

    /// Changes the surfaces of several projectors as one step.
    fn steps_all(&mut self, beams: &[String], change: impl FnOnce(&mut Mapping)) {
        let surfaces = |of: &String| (of.clone(), self.mapping.surfaces(of).to_vec());
        let before = beams.iter().map(surfaces).collect();
        change(&mut self.mapping);
        self.remembers(before);
        (self.nudged, self.divides, self.softens) = (None, None, None);
        let count = self.surfaces().len();
        self.chosen = self.chosen.filter(|of| of.surface < count);
        self.is_changed();
    }

    /// The last step in which something of the output that one sees has changed.
    fn step(&self) -> Option<usize> {
        self.before
            .iter()
            .rposition(|of| changes(of, self.output.as_ref()))
    }

    /// Goes back over that step. What has changed in it for another projector goes back, too, unless one has gone on there
    /// since: it then stays, and one can go back over it once one sees that projector.
    fn goes_back(&mut self) {
        if let Some(step) = self.step() {
            let later = self.before.split_off(step + 1);
            let step = self.before.pop().unwrap_or_default();
            let goes_on =
                |(output, _): &(String, _)| later.iter().any(|of| changes(of, Some(output)));
            let (stays, back): (Step, Step) = step.into_iter().partition(goes_on);
            for (output, before) in back {
                self.mapping.change(&output, |of| *of = before);
            }
            self.before.extend((!stays.is_empty()).then_some(stays));
            self.before.extend(later);
            self.nudged = None;
            let is_there = |of: &Chosen| {
                let surface = self.surfaces().get(of.surface);
                surface.is_some_and(|surface| {
                    let count = |side| surface.points(side).len();
                    of.point.is_none_or(|(side, k)| k < count(side))
                })
            };
            self.chosen = self.chosen.filter(is_there);
            self.is_changed();
        }
    }

    /// Lets go of what one drags: it stays where it is, as one step.
    fn lets_go(&mut self) {
        if let Some(drags) = self.drags.take() {
            self.nudged = None;
            self.can_go_back_to(drags.before);
        }
    }

    /// Writes what is new, once nobody holds it. The window asks for this in each of its pictures, also where the area is
    /// not to be seen.
    pub fn keep(&mut self, ui: &Ui) {
        if !std::mem::take(&mut self.is_seen) {
            self.lets_go();
        }
        let is_held = self.drags.is_some() || ui.input(|of| of.pointer.any_down());
        if self.mapping == self.kept {
            self.refused = None;
            return;
        }
        if is_held || self.unread.is_some() {
            return;
        }
        let now = ui.input(|of| of.time);
        if let Some((_, again)) = &self.refused
            && now < *again
        {
            let rest = Duration::from_secs_f64((again - now).min(AGAIN));
            return ui.ctx().request_repaint_after(rest);
        }
        self.refused = self.writes().err().map(|problem| (problem, now + AGAIN));
        // The line that says so stands elsewhere in the window.
        ui.ctx().request_repaint();
    }

    fn writes(&mut self) -> Result<(), String> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if !self.replaces {
            match Mapping::of(file) {
                Err(problem) => {
                    self.unread = Some(problem);
                    return Ok(());
                }
                // Another window with this program, or a file that one has copied there. One that is gone changes nothing.
                Ok(there) if there != self.kept && there != Mapping::default() => {
                    self.mapping.takes_over(&self.kept, &there);
                }
                Ok(_) => {}
            }
        }
        self.mapping.keep(file)?;
        (self.kept, self.replaces) = (self.mapping.clone(), false);
        self.is_changed();
        Ok(())
    }

    /// Shows both sides of a picture of this size, and takes what one does there. Gives the beam that one chooses to see
    /// in its place.
    pub fn show(&mut self, picture: Option<[u32; 2]>, wall: &Wall, ui: &mut Ui) -> Option<Beam> {
        self.is_seen = true;
        let mut chosen = None;
        let frame = Frame::central_panel(ui.style());
        frame.show(ui, |ui| {
            if wall.beams.len() > 1 {
                chosen = self.chooses_among(&wall.beams, ui);
            }
            self.shows_both(picture, wall, ui);
        });
        chosen
    }

    /// What can be thrown, and which of that one sees.
    fn chooses_among(&self, beams: &[Beam], ui: &mut Ui) -> Option<Beam> {
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for beam in beams {
                let name = beam.to_string();
                let is_seen = self.output.as_ref() == Some(&name);
                if ui.selectable_label(is_seen, name).clicked() && !is_seen {
                    chosen = Some(beam.clone());
                }
            }
        });
        chosen
    }

    fn shows_both(&mut self, picture: Option<[u32; 2]>, wall: &Wall, ui: &mut Ui) {
        match picture.filter(|_| self.output.is_some()) {
            Some(picture) => {
                self.says(picture, wall, ui);
                if are_beside(picture, ui.available_size()) {
                    ui.columns_const(|[left, right]| {
                        self.shows(Side::Picture, picture, left);
                        self.shows(Side::Wall, picture, right);
                    });
                } else {
                    let half = Vec2::new(ui.available_width(), ui.available_height() / 2.0);
                    for side in [Side::Picture, Side::Wall] {
                        let above = Layout::top_down(Align::Min);
                        ui.allocate_ui_with_layout(half, above, |ui| self.shows(side, picture, ui));
                    }
                }
            }
            None => {
                ui.weak("The program shows no picture that one could lay on a wall.");
            }
        }
    }

    /// The buttons above both sides.
    fn says(&mut self, picture: [u32; 2], wall: &Wall, ui: &mut Ui) {
        let yellow = ui.visuals().warn_fg_color;
        if let Some(problem) = &self.unread {
            let mut is_replaced = false;
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(yellow, format!("{problem}. Nothing is kept until you"));
                is_replaced = ui.button(REPLACES).clicked();
            });
            if is_replaced {
                (self.unread, self.replaces) = (None, true);
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(NEW).clicked() {
                let added = self.steps(|of| {
                    let free = |name: &String| of.iter().all(|of| of.name != *name);
                    let name = (1..).map(|k: usize| k.to_string()).find(free);
                    let name = name.unwrap_or_default();
                    // The first one leaves the wall as it was, where the picture lies there as a whole.
                    let mut surface = match of.is_empty() {
                        true => Surface::whole(name),
                        false => Surface::middle(name),
                    };
                    if let Some(first) = of.first() {
                        surface.is_curved(first.curve());
                    }
                    of.push(surface);
                    of.len() - 1
                });
                let chosen = added.map(|surface| Chosen {
                    surface,
                    point: None,
                });
                self.chooses(chosen);
                self.is_pressed = true;
            }
            let can_go_back = self.step().is_some();
            let undo = ui.add_enabled(can_go_back, egui::Button::new(UNDO));
            if undo.clicked() {
                self.goes_back();
                self.is_pressed = true;
            }
            if ui.checkbox(&mut self.has_a_grid, GRID).changed() {
                self.is_changed();
            }
            if wall.shared.len() > 1 {
                self.shares(picture, &wall.shared, ui);
            }
            for k in 0..self.surfaces().len() {
                let is_chosen = self.chosen.is_some_and(|of| of.surface == k);
                let name = RichText::new(&self.surfaces()[k].name).color(colour(k));
                if ui.selectable_label(is_chosen, name).clicked() {
                    self.chooses(Some(Chosen {
                        surface: k,
                        point: None,
                    }));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            // With buttons or without, what lies below stays where it is under the mouse.
            let text = ui.text_style_height(&egui::TextStyle::Button);
            let button = text + 2.0 * ui.spacing().button_padding.y;
            ui.set_min_height(button.max(ui.spacing().interact_size.y));
            self.says_of_the_chosen(ui);
        });
    }

    /// The buttons for a picture that several projectors throw.
    fn shares(&mut self, picture: [u32; 2], shared: &[(Beam, [u32; 2])], ui: &mut Ui) {
        let beams: Vec<String> = shared.iter().map(|(of, _)| of.to_string()).collect();
        let lies = ui.button(BESIDE).on_hover_text(
            "Shares the picture out: each projector throws a part of it, the first one the left end. What lies on them until now goes.",
        );
        let mut overlap = self.overlap.unwrap_or(OVERLAP);
        let number = DragValue::new(&mut overlap).range(0.0..=50.0).speed(0.2);
        let number = ui.add(number.suffix(" %"));
        if number
            .on_hover_text("By how much of itself each one overlaps the next")
            .changed()
        {
            self.overlap = Some(overlap);
        }
        if lies.clicked() {
            let screens: Vec<[u32; 2]> = shared.iter().map(|(_, size)| *size).collect();
            let parts = Surface::side_by_side(picture, &screens, overlap / 100.0);
            self.steps_all(&beams, |mapping| {
                for (beam, mut part) in beams.iter().zip(parts) {
                    mapping.change(beam, |of| {
                        if let Some(first) = of.first() {
                            part.is_curved(first.curve());
                        }
                        *of = vec![part];
                    });
                }
            });
            self.is_pressed = true;
        }
        let softens = ui.button(SOFTENS).on_hover_text(
            "Makes the edges of the surfaces soft where two projectors throw the same part of the picture, and all others hard.",
        );
        if softens.clicked() {
            self.steps_all(&beams, |mapping| mapping.softens(&beams));
            self.is_pressed = true;
        }
    }

    /// How soft each side of a surface is, and the curve of the projector.
    fn softness(&mut self, k: usize, surface: &Surface, ui: &mut Ui) {
        let mut soft = surface.soft();
        let mut curve = surface.curve();
        let mut is_changed = false;
        let mut softens = self.softens.filter(|of| *of == k);
        // As one sees them: around the surface from above.
        for (side, name) in ["above", "right", "below", "left"].into_iter().enumerate() {
            ui.horizontal(|ui| {
                let mut wide = 100.0 * soft[side];
                let number = DragValue::new(&mut wide).range(0.0..=100.0).speed(0.2);
                let number = ui.add(number.max_decimals(1).suffix(" %"));
                ui.label(name);
                if number.drag_started() || number.gained_focus() {
                    softens = None;
                }
                if number.changed() {
                    (soft[side], is_changed) = (wide / 100.0, true);
                }
            });
        }
        ui.horizontal(|ui| {
            let number = DragValue::new(&mut curve).range(CURVES[0]..=CURVES[1]);
            let number = ui.add(number.speed(0.01).max_decimals(2));
            ui.label("curve of the projector").on_hover_text(
                "Where the overlap is brighter than what lies beside it, a larger number makes it darker, and the other way round. It is that of all surfaces of this projector.",
            );
            if number.drag_started() || number.gained_focus() {
                softens = None;
            }
            is_changed |= number.changed();
        });
        if is_changed {
            let change = |of: &mut Vec<Surface>| {
                of[k].is_soft(soft);
                for of in of {
                    of.is_curved(curve);
                }
            };
            match softens {
                Some(_) => self.change(change),
                None => self.steps(change),
            };
            softens = Some(k);
        }
        self.softens = softens;
    }

    /// The buttons for the surface that one has chosen.
    fn says_of_the_chosen(&mut self, ui: &mut Ui) {
        let chosen = self.chosen.map(|of| of.surface);
        let Some((k, surface)) = chosen.and_then(|k| Some((k, self.surfaces().get(k)?.clone())))
        else {
            let says = match self.surfaces() {
                [] => {
                    "Without a surface the wall shows the picture as its output says. Here one sees all of it."
                }
                _ => {
                    "Drag a corner, or a surface as a whole. The arrows move what is chosen by one texel."
                }
            };
            ui.weak(says);
            return;
        };
        let mut name = surface.name.clone();
        let field = TextEdit::singleline(&mut name).id_salt("the name of a surface");
        if ui.add(field.desired_width(90.0)).changed() {
            // Not letter by letter: one goes back over a surface, not over its name.
            self.change(|of| of[k].name = name);
        }
        let mut cells = surface.cells();
        ui.label("grid");
        let mut is_divided = false;
        for of in &mut cells {
            let number = ui.add(DragValue::new(of).range(1..=CELLS).speed(0.05));
            if number.drag_started() || number.gained_focus() {
                self.divides = None;
            }
            is_divided |= number.changed();
        }
        if is_divided {
            // The points have other numbers then.
            self.chooses(Some(Chosen {
                surface: k,
                point: None,
            }));
            let goes_on = |(of, before): &(usize, Surface)| {
                let mut before = before.clone();
                before.is_divided(surface.cells());
                *of == k && before == surface
            };
            let before = self.divides.take().filter(goes_on);
            let is_new = before.is_none();
            let (_, before) = before.unwrap_or_else(|| (k, surface.clone()));
            let mut divided = before.clone();
            divided.is_divided(cells);
            let change = |of: &mut Vec<Surface>| of[k] = divided;
            if is_new {
                self.steps(change);
            } else {
                self.change(change);
            }
            self.divides = Some((k, before));
        }
        let stays = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        MenuButton::new(SOFT)
            .config(stays)
            .ui(ui, |ui| self.softness(k, &surface, ui));
        if surface.is_bent() && self.presses(FLAT, ui) {
            self.steps(|of| of[k].is_flat_again());
        }
        if self.presses(TURNS, ui) {
            self.steps(|of| of[k].turns());
        }
        if self.presses(MIRRORS, ui) {
            self.steps(|of| of[k].mirrors());
        }
        let last = self.surfaces().len() - 1;
        if k < last && self.presses(FRONT, ui) {
            self.steps(|of| of[k..].rotate_left(1));
            self.chooses(Some(Chosen {
                surface: last,
                point: None,
            }));
        }
        if self.presses(GONE, ui) {
            self.steps(|of| of.remove(k));
            self.chooses(None);
        }
    }

    /// Whether one presses this button. The keys count for the wall then.
    fn presses(&mut self, text: &str, ui: &mut Ui) -> bool {
        let is_pressed = ui.button(text).clicked();
        self.is_pressed |= is_pressed;
        is_pressed
    }

    /// One side: what lies there, and what one does to it.
    fn shows(&mut self, side: Side, picture: [u32; 2], ui: &mut Ui) {
        ui.weak(match side {
            Side::Picture => PROGRAM,
            Side::Wall => WALL,
        });
        let place = ui.available_rect_before_wrap();
        let id = ui.scope_id().with(match side {
            Side::Picture => PROGRAM,
            Side::Wall => WALL,
        });
        let hand = ui.interact(place, id, Sense::click_and_drag());
        if side == Side::Wall && std::mem::take(&mut self.is_pressed) {
            hand.request_focus();
        }
        ui.advance_cursor_after_rect(place);
        let held = self.drags.as_ref().filter(|of| of.side == side);
        let seen = held.map_or_else(|| self.seen(side), |of| of.seen);
        let whole = lies(seen, picture, place);
        self.takes(side, whole, seen, picture, &hand, ui);
        let painter = ui.painter_at(place);
        painter.rect_filled(place, 0.0, Color32::BLACK);
        match side {
            Side::Picture => {
                let all = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                painter.image(PICTURE, whole, all, Color32::WHITE);
            }
            Side::Wall => self.thrown.paint(&painter, whole),
        }
        let edge = Stroke::new(1.0, Color32::from_gray(0x60));
        painter.rect_stroke(whole, 0.0, edge, egui::StrokeKind::Outside);
        let near = hand.hover_pos().and_then(|at| self.under(side, whole, at));
        if near.is_some_and(|of| of.point.is_some()) {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        for (k, surface) in self.surfaces().iter().enumerate() {
            let is_chosen = self.chosen.is_some_and(|of| of.surface == k);
            let line = Stroke::new(if is_chosen { 2.0 } else { 1.0 }, colour(k));
            let points = surface.points(side).into_iter().map(|at| on(whole, at));
            let points: Vec<Pos2> = points.collect();
            for line_of in lines(surface, side, whole) {
                painter.add(Shape::line(line_of, line));
            }
            for (j, at) in points.into_iter().enumerate() {
                let is_it = |of: Chosen| of.surface == k && of.point == Some((side, j));
                let fill = if self.chosen.is_some_and(is_it) {
                    Color32::WHITE
                } else if near.is_some_and(is_it) {
                    colour(k)
                } else {
                    Color32::BLACK
                };
                let is_small = !is_chosen && near.is_none_or(|of| of.surface != k);
                let size = if is_small { 0.6 * POINT } else { POINT };
                painter.circle(at, size, fill, line);
            }
        }
    }

    /// What is to be seen on this side: the picture with something around it, and every surface.
    fn seen(&self, side: Side) -> Rect {
        let around = AROUND as f32;
        let corner = |at: f32| Pos2::new(at, at);
        let mut seen = Rect::from_min_max(corner(-around), corner(1.0 + around));
        for at in self.surfaces().iter().flat_map(|of| of.points(side)) {
            let at = Pos2::new(at[0] as f32, at[1] as f32);
            seen = seen.union(Rect::from_center_size(at, Vec2::splat(around)));
        }
        seen
    }

    /// The point or the surface at this place of the window. The chosen surface goes before the others, and any point before
    /// what lies around it.
    fn under(&self, side: Side, whole: Rect, at: Pos2) -> Option<Chosen> {
        let chosen = self.chosen.map(|of| of.surface);
        let all = (0..self.surfaces().len()).rev();
        let mut order: Vec<usize> = all.collect();
        order.sort_by_key(|k| Some(*k) != chosen);
        let point = order.iter().find_map(|&surface| {
            let points = self.surfaces().get(surface)?.points(side).into_iter();
            let points = points.map(|of| on(whole, of).distance(at)).enumerate();
            let near = points.filter(|(_, far)| *far <= NEAR);
            let (k, _) = near.min_by(|a, b| a.1.total_cmp(&b.1))?;
            Some(Chosen {
                surface,
                point: Some((side, k)),
            })
        });
        let there = within(whole, at);
        let lies_there = |surface: &usize| match side {
            Side::Picture => is_in(&self.surfaces()[*surface].corners(side), there),
            Side::Wall => self.thrown.lies_at(*surface, there),
        };
        point.or_else(|| {
            order.into_iter().find(lies_there).map(|surface| Chosen {
                surface,
                point: None,
            })
        })
    }

    /// The point of another surface that lies near this place, so that two can share an edge.
    fn meets(&self, side: Side, whole: Rect, surface: usize, at: Point) -> Option<Point> {
        let others = self.surfaces().iter().enumerate();
        let others = others.filter(|(k, _)| *k != surface);
        let points = others.flat_map(|(_, of)| of.points(side));
        let far = |of: &Point| on(whole, *of).distance(on(whole, at));
        let near = points.filter(|of| far(of) <= MEETS);
        near.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Takes what the mouse and the keys do on this side.
    fn takes(
        &mut self,
        side: Side,
        whole: Rect,
        seen: Rect,
        picture: [u32; 2],
        hand: &Response,
        ui: &Ui,
    ) {
        let begins = ui.input(|of| of.pointer.press_origin());
        if hand.drag_started_by(egui::PointerButton::Primary)
            && let Some(at) = begins
            && let Some(chosen) = self.under(side, whole, at)
        {
            self.chooses(Some(chosen));
            let mouse = within(whole, at);
            let from = match chosen.point {
                Some((_, k)) => {
                    let point = self.surfaces()[chosen.surface].points(side)[k];
                    [point[0] - mouse[0], point[1] - mouse[1]]
                }
                None => mouse,
            };
            self.drags = Some(Drags {
                side,
                from,
                before: self.surfaces().to_vec(),
                seen,
            });
        } else if hand.clicked()
            && let Some(at) = hand.interact_pointer_pos()
        {
            let chosen = self.under(side, whole, at);
            self.chooses(chosen);
        }
        if hand.clicked() || hand.drag_started() {
            hand.request_focus();
        }
        self.drags_on(side, whole, hand, ui);
        if hand.has_focus() {
            self.is_typed(side, picture, hand.id, ui);
        }
    }

    /// What one holds goes with the mouse. A corner that would dent its surface stays where it could be last.
    fn drags_on(&mut self, side: Side, whole: Rect, hand: &Response, ui: &Ui) {
        let Some(drags) = self.drags.take_if(|of| of.side == side) else {
            return;
        };
        let is_taken_back = ui.input_mut(|of| of.consume_key(Modifiers::NONE, Key::Escape));
        if is_taken_back {
            self.change(|of| *of = drags.before);
            return;
        }
        if let (Some(at), Some(chosen)) = (hand.interact_pointer_pos(), self.chosen) {
            let is_free = ui.input(|of| of.modifiers.alt);
            let (at, from) = (within(whole, at), drags.from);
            let to = [at[0] + from[0], at[1] + from[1]];
            let met = self.meets(side, whole, chosen.surface, to);
            let to = met.filter(|_| !is_free).unwrap_or(to);
            // All of a surface is moved from where it was, so that it does not stay behind where it met an edge.
            let before = drags.before.get(chosen.surface).cloned();
            self.change(|of| {
                let Some(surface) = of.get_mut(chosen.surface) else {
                    return;
                };
                match (chosen.point, before) {
                    (Some((_, k)), _) => {
                        surface.puts(side, k, to);
                    }
                    (None, Some(mut before)) => {
                        before.moves(side, [at[0] - from[0], at[1] - from[1]]);
                        *surface = before;
                    }
                    (None, None) => {}
                }
            });
        }
        self.drags = Some(drags);
        if !hand.dragged() {
            self.lets_go();
        }
    }

    /// The arrows move what is chosen by a texel of the picture, with Shift by ten.
    fn is_typed(&mut self, side: Side, picture: [u32; 2], id: Id, ui: &Ui) {
        // Else they lead to the next button.
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|of| of.set_focus_lock_filter(id, filter));
        if self.drags.is_some() {
            return;
        }
        let arrows = [
            (Key::ArrowLeft, [-1.0, 0.0]),
            (Key::ArrowRight, [1.0, 0.0]),
            (Key::ArrowUp, [0.0, -1.0]),
            (Key::ArrowDown, [0.0, 1.0]),
        ];
        let mut by = [0.0; 2];
        ui.input_mut(|of| {
            for (modifiers, far) in [(Modifiers::SHIFT, 10.0), (Modifiers::NONE, 1.0)] {
                for (key, way) in arrows {
                    let times = far * of.count_and_consume_key(modifiers, key) as f64;
                    by = [0, 1].map(|k| by[k] + times * way[k] / f64::from(picture[k]));
                }
            }
        });
        if ui.input_mut(|of| of.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.goes_back();
        }
        let chosen = self.chosen.filter(|_| by != [0.0; 2]);
        let Some(chosen) = chosen else {
            return;
        };
        let before = self.surfaces().to_vec();
        self.change(|of| {
            let Some(surface) = of.get_mut(chosen.surface) else {
                return;
            };
            match chosen.point {
                Some((side, k)) => {
                    let at = surface.points(side)[k];
                    surface.puts(side, k, [at[0] + by[0], at[1] + by[1]]);
                }
                None => {
                    surface.moves(side, by);
                }
            }
        });
        // At an edge nothing moves, and then there is nothing to go back over.
        if self.nudged != Some(chosen) && before != self.surfaces() {
            self.can_go_back_to(before);
            self.nudged = Some(chosen);
        }
    }
}

/// Whether the two sides are larger beside each other than one above the other.
fn are_beside(picture: [u32; 2], place: Vec2) -> bool {
    let sides = Vec2::from(picture.map(|side| side as f32));
    let fits = |place: Vec2| (place / sides).min_elem();
    fits(place * Vec2::new(0.5, 1.0)) >= fits(place * Vec2::new(1.0, 0.5))
}

/// Where the picture lies in this place of the window, so that all that is to be seen has room.
fn lies(seen: Rect, picture: [u32; 2], place: Rect) -> Rect {
    let sides = Vec2::from(picture.map(|side| side as f32));
    let needs = seen.size() * sides;
    let scale = (place.width() / needs.x).min(place.height() / needs.y);
    let sides = sides * scale;
    let from = place.center() - seen.center().to_vec2() * sides;
    Rect::from_min_size(from, sides)
}

/// A place of the window, counted from 0 to 1 over this one.
fn within(whole: Rect, at: Pos2) -> Point {
    let at = (at - whole.min) / whole.size();
    [f64::from(at.x), f64::from(at.y)]
}

/// Whether a place lies within these corners, which have no dent.
fn is_in(corners: &[Point; 4], at: Point) -> bool {
    let sides = [0, 1, 2, 3].map(|k| {
        let [a, b] = [corners[k], corners[(k + 1) % 4]];
        (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0])
    });
    sides.iter().all(|of| *of >= 0.0) || sides.iter().all(|of| *of <= 0.0)
}

/// The lines of a surface: around its corners in the picture, along its grid on the wall.
fn lines(surface: &Surface, side: Side, whole: Rect) -> Vec<Vec<Pos2>> {
    if side == Side::Picture {
        let corners = surface.corners(side);
        let around = (0..=4).map(|k| on(whole, corners[k % 4]));
        return vec![around.collect()];
    }
    let [across, down] = surface.cells();
    // A line of one that is flat is straight.
    let pieces = if surface.is_bent() { 32 } else { 1 };
    let line = |at: &dyn Fn(f64) -> Point| {
        let points = (0..=pieces).map(|k| f64::from(k) / f64::from(pieces));
        let points = points.map(|of| on(whole, surface.on_the_wall(at(of))));
        points.collect::<Vec<Pos2>>()
    };
    let columns = (0..=across).map(|k| k as f64 / across as f64);
    let columns = columns.map(|x| line(&|of| [x, of]));
    let rows = (0..=down).map(|k| k as f64 / down as f64);
    let rows = rows.map(|y| line(&|of| [of, y]));
    columns.chain(rows).collect()
}
