//! The graph of the program that performs, on a sheet that one moves and enlarges with the mouse. It is only to look
//! at: what it shows is what the text says, and how it looks says `fugator::graph::look`.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use egui::epaint::{CubicBezierShape, QuadraticBezierShape};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Color32, CornerRadius, Event, FontFamily, FontId, Frame, MouseWheelUnit, Painter,
    PointerButton, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use fugator::graph::drawing::{Mark, Piece, Step, Way, Word, drawing};
use fugator::graph::look::{CHOSEN, Colour, GROUND, Ink, KEY, Letters, THICK};
use fugator::graph::{Graph, Kind, Layout, Point, of_text};
use fugator::project::Project;

use crate::fonts::bold_code;

/// How small and how large one makes it with the wheel, and how small it is at first: below that nobody reads its words.
const LEAST: f32 = 0.05;
const MOST: f32 = 4.0;
const READABLE: f32 = 0.5;

/// How small the whole of it can get. Where that is not enough, it is longer than a program can be.
const TINY: f32 = 1e-4;

/// How much one notch of the wheel enlarges it.
const NOTCH: f32 = 1.2;

/// How much of it stays in sight at least, in points.
const IN_SIGHT: f32 = 40.0;

/// How many letters of the text of a node are shown.
const LONGEST: usize = 200;

/// How wide a letter is at least that is drawn at all, in points.
const LEGIBLE: f32 = 2.0;

/// How much room the words that say what the colours mean need, in points.
const ROOM: f32 = 30.0;

/// How often it looks whether a graph has been laid out, while nothing else asks for a frame.
const PATIENCE: Duration = Duration::from_millis(20);

/// The sheet with the graph of a program.
#[derive(Default)]
pub struct Sheet {
    /// The graph of the last program that was laid out, or why it has none.
    drawn: Option<Result<Drawn, &'static str>>,
    /// Where the graph of the program comes from that performs now, as long as that is not laid out.
    coming: Option<Receiver<Result<Drawn, &'static str>>>,
    fits: Fits,
    /// The view of the last frame; none before the graph is seen for the first time.
    view: Option<View>,
    chosen: Option<Chosen>,
    /// Where it stands; none where it is not seen.
    place: Option<Rect>,
}

/// How the graph fits into its area.
#[derive(Clone, Copy, Default)]
enum Fits {
    #[default]
    AsAtFirst,
    /// All of it is seen, however small it gets.
    Whole,
    /// It stands where someone has moved it, however large the graph and the area get.
    Moved(View),
}

/// A graph, laid out and ready to be drawn.
struct Drawn {
    project: Project,
    graph: Graph,
    layout: Layout,
    steps: Vec<Step>,
}

/// A node that stands out, with its wires.
struct Chosen {
    node: usize,
    wires: Vec<usize>,
}

/// How large the graph is shown, and where its upper left corner stands, from that of the area.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    scale: f32,
    at: Vec2,
}

/// What one asks for with a button.
enum Asked {
    Whole,
    /// As large as it is meant to be read.
    OwnSize,
}

impl Drawn {
    fn of(project: Project) -> Result<Drawn, &'static str> {
        let none = "The text cannot be read, so it has no graph.";
        let graph = of_text(project.written()).map_err(|_| none)?;
        let layout = Layout::of(&graph);
        let steps = drawing(&graph, &layout);
        Ok(Drawn {
            project,
            graph,
            layout,
            steps,
        })
    }

    fn size(&self) -> Vec2 {
        // One without a node still has a side to divide by.
        let sides = [self.layout.width, self.layout.height];
        Vec2::from(sides.map(|side| (side as f32).max(1.0)))
    }

    /// The innermost node at this place of the sheet. What lies in a region stands behind it in the list. `main` is
    /// only where the others stand.
    fn at(&self, at: Pos2) -> Option<usize> {
        let nodes = self.graph.nodes.iter().zip(&self.layout.boxes);
        let node = nodes.rev().position(|(of, place)| {
            let place = Rect::from_min_size(
                Pos2::new(place.x as f32, place.y as f32),
                Vec2::new(place.width as f32, place.height as f32),
            );
            place.contains(at) && !matches!(of.kind, Kind::Main | Kind::Divider)
        });
        node.map(|from_behind| self.graph.nodes.len() - 1 - from_behind)
    }

    /// What there is to say about a node: first the line in its file where it begins, and last what stands there.
    fn says(&self, node: usize) -> String {
        let of = &self.graph.nodes[node];
        let (file, line) = self.project.place(of.line);
        let file = match self.project.files().count() {
            1 => String::new(),
            _ => format!("{} ", file.name),
        };
        let written = &self.project.written()[of.range.clone()];
        let mut words: String = written.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some((longest, _)) = words.char_indices().nth(LONGEST) {
            words.truncate(longest);
            words.push('…');
        }
        let says = self.graph.says(node).join(", ");
        let says = [format!("{file}line {line}:"), says, words];
        let says = says.into_iter().filter(|says| !says.is_empty());
        says.collect::<Vec<_>>().join("  ")
    }
}

impl View {
    /// The whole graph in the middle of an area, but no larger than it is.
    fn whole(graph: Vec2, area: Vec2) -> View {
        let sides = area / graph;
        View::in_the_middle(sides.min_elem().clamp(TINY, 1.0), graph, area)
    }

    /// As one sees it at first: the whole of it, or where its words would be too small, its beginning.
    fn at_first(graph: Vec2, area: Vec2) -> View {
        let whole = View::whole(graph, area);
        if whole.scale >= READABLE {
            return whole;
        }
        let scale = (area.x / graph.x).clamp(READABLE, 1.0);
        let View { at, .. } = View::in_the_middle(scale, graph, area);
        View {
            scale,
            at: at.max(Vec2::ZERO),
        }
    }

    fn in_the_middle(scale: f32, graph: Vec2, area: Vec2) -> View {
        View {
            scale,
            at: (area - scale * graph) / 2.0,
        }
    }

    /// Enlarged by this factor; what is at this point of the area stays there.
    fn enlarged(self, by: f32, around: Vec2) -> View {
        // The whole of a long program may be smaller than that.
        let scale = (self.scale * by).clamp(LEAST.min(self.scale), MOST);
        View {
            scale,
            at: around - (around - self.at) * (scale / self.scale),
        }
    }

    /// Moved back as far as it needs for a piece of the graph to stay in sight.
    fn in_sight(self, graph: Vec2, area: Vec2) -> View {
        let least = Vec2::splat(IN_SIGHT) - self.scale * graph;
        let most = (area - Vec2::splat(IN_SIGHT)).max(least);
        View {
            at: self.at.clamp(least, most),
            ..self
        }
    }
}

impl Sheet {
    /// This program performs from now on. As long as its graph is not laid out, one sees the one before.
    pub fn has(&mut self, project: Project) {
        let (out, coming) = channel();
        // That of a long program takes longer than a frame.
        std::thread::spawn(move || {
            // Nobody waits for it any more where another program performs meanwhile.
            let _ = out.send(Drawn::of(project));
        });
        self.coming = Some(coming);
    }

    /// Whether the graph is that of the program that performs.
    pub fn is_ready(&self) -> bool {
        self.coming.is_none()
    }

    /// Nobody sees it, as long as it is not shown again.
    pub fn hides(&mut self) {
        self.place = None;
    }

    /// Where it stands in the window; none where it is not seen.
    pub fn place(&self) -> Option<Rect> {
        self.place
    }

    /// Where the node stands in the window that is the first with this title; none where there is none.
    pub fn place_of(&self, title: &str) -> Option<Rect> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let at = drawn.layout.boxes[node];
        let corner = Point { x: at.x, y: at.y };
        let size = view.scale * Vec2::new(at.width as f32, at.height as f32);
        Some(Rect::from_min_size(view.of(place, corner), size))
    }

    fn takes(&mut self, ui: &Ui) {
        let Some(coming) = &self.coming else {
            return;
        };
        let drawn = match coming.try_recv() {
            Ok(drawn) => drawn,
            Err(TryRecvError::Empty) => return ui.ctx().request_repaint_after(PATIENCE),
            Err(TryRecvError::Disconnected) => Err("The graph of this program cannot be drawn."),
        };
        // Its nodes are others, even where they have the same numbers.
        (self.drawn, self.coming, self.chosen) = (Some(drawn), None, None);
    }

    /// Shows it, and below it what there is to say about the node that is chosen, or else what the colours mean.
    pub fn show(&mut self, ui: &mut Ui) {
        self.takes(ui);
        let ground = Frame::NONE.fill(colour(GROUND));
        let below = egui::Panel::bottom("graph says");
        let asked = below.show(ui, |ui| self.says(ui)).inner;
        let central = egui::CentralPanel::default().frame(ground);
        central.show(ui, |ui| self.shows(ui, asked));
    }

    /// The line below the graph. It gives the view that one asks for there.
    fn says(&self, ui: &mut Ui) -> Option<Asked> {
        let mut asked = None;
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        ui.horizontal(|ui| {
            let right = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(right, |ui| {
                if ui.small_button("whole").clicked() {
                    asked = Some(Asked::Whole);
                }
                if ui.small_button("100%").clicked() {
                    asked = Some(Asked::OwnSize);
                }
                let left = egui::Layout::left_to_right(egui::Align::Center);
                ui.with_layout(left, |ui| match &self.chosen {
                    Some(of) => drop(ui.add(egui::Label::new(drawn.says(of.node)).truncate())),
                    None => {
                        for (is, what) in KEY {
                            // Beyond the room there is they would lie over the buttons.
                            if ui.available_width() > ROOM {
                                let what = RichText::new(what).small().color(colour(is));
                                ui.add(egui::Label::new(what).truncate());
                            }
                        }
                    }
                });
            });
        });
        asked
    }

    fn shows(&mut self, ui: &mut Ui, asked: Option<Asked>) {
        let place = ui.available_rect_before_wrap();
        self.place = Some(place);
        let hand = ui.allocate_rect(place, Sense::click_and_drag());
        let drawn = match &self.drawn {
            Some(Ok(drawn)) => drawn,
            Some(Err(why)) => {
                let middle = Rect::from_center_size(place.center(), 0.8 * place.size());
                ui.put(middle, egui::Label::new(RichText::new(*why).weak()));
                return;
            }
            None => return,
        };
        let (graph, area) = (drawn.size(), place.size());
        if let Some(Asked::Whole) = asked {
            self.fits = Fits::Whole;
        }
        let before = match self.fits {
            Fits::AsAtFirst => View::at_first(graph, area),
            Fits::Whole => View::whole(graph, area),
            Fits::Moved(view) => view.in_sight(graph, area),
        };
        let mut view = match asked {
            Some(Asked::OwnSize) => View::in_the_middle(1.0, graph, area),
            _ => before,
        };
        if hand.dragged_by(PointerButton::Primary) || hand.dragged_by(PointerButton::Middle) {
            // It begins to be dragged only when the hand has moved some way.
            view.at += match hand.drag_started() {
                true => hand.total_drag_delta().unwrap_or_default(),
                false => hand.drag_delta(),
            };
        }
        if let Some(at) = hand.hover_pos() {
            view = turned(view, at - place.min, ui);
        }
        if view != before || matches!(asked, Some(Asked::OwnSize)) {
            view = view.in_sight(graph, area);
            self.fits = Fits::Moved(view);
        }
        self.view = Some(view);
        let at = hand.interact_pointer_pos();
        if let Some(at) = at.filter(|_| hand.clicked()) {
            let at = (at - place.min - view.at) / view.scale;
            let node = drawn.at(at.to_pos2());
            self.chosen = node.map(|node| Chosen {
                node,
                wires: drawn.graph.wires_of(node),
            });
            if node.is_none() && hand.double_clicked() {
                self.fits = Fits::Whole;
                ui.ctx().request_repaint();
            }
        }
        let brush = Brush {
            painter: ui.painter_at(place),
            place,
            view,
            bold: bold_code(),
            wide: ui.fonts_mut(|of| of.glyph_width(&FontId::monospace(MEASURE), 'm')) / MEASURE,
        };
        brush.draws(drawn, self.chosen.as_ref());
    }
}

/// The size at which it finds out how wide a letter is.
const MEASURE: f32 = 64.0;

/// The view after what was turned at the wheel or moved on a pad: a wheel enlarges, a pad moves, and enlarges with the
/// key for that or with two fingers.
fn turned(mut view: View, at: Vec2, ui: &Ui) -> View {
    ui.input(|input| {
        for event in &input.events {
            match event {
                Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta,
                    modifiers,
                    ..
                } if !modifiers.command => view.at += *delta,
                Event::MouseWheel { unit, delta, .. } => {
                    let notches = match unit {
                        MouseWheelUnit::Point => delta.y / 50.0,
                        MouseWheelUnit::Line => delta.y,
                        MouseWheelUnit::Page => 4.0 * delta.y,
                    };
                    view = view.enlarged(NOTCH.powf(notches), at);
                }
                Event::Zoom(by) => view = view.enlarged(*by, at),
                _ => {}
            }
        }
    });
    view
}

impl View {
    /// Where a point of the sheet stands in the window.
    fn of(self, place: Rect, point: Point) -> Pos2 {
        place.min + self.at + self.scale * Vec2::new(point.x as f32, point.y as f32)
    }
}

fn colour(Colour(red, green, blue): Colour) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

/// How a shape is drawn, as large as it is shown.
struct Inked {
    fill: Color32,
    stroke: Stroke,
    /// How long the dashes of its line are and how far apart, if it has some.
    dash: Option<[f32; 2]>,
}

/// What draws the marks of a graph.
struct Brush {
    painter: Painter,
    place: Rect,
    view: View,
    /// How wide a letter is of a font of size 1.
    wide: f32,
    /// The font of the bold ones.
    bold: FontFamily,
}

impl Brush {
    fn draws(&self, drawn: &Drawn, chosen: Option<&Chosen>) {
        let mut steps = drawn.steps.iter();
        let mut node = None;
        while let Some(step) = steps.next() {
            match step {
                Step::Into(of) => {
                    node = Some(*of);
                    let at = &drawn.layout.boxes[*of];
                    // Pins, numbers and thick lines reach over the edge.
                    if !self.rect(at).expand(12.0).intersects(self.place) {
                        // Nothing of it is in sight, and nothing in it either.
                        let mut open = 1;
                        for step in steps.by_ref() {
                            match step {
                                Step::Into(_) => open += 1,
                                Step::Out => open -= 1,
                                Step::Mark(_) => {}
                            }
                            if open == 0 {
                                break;
                            }
                        }
                    }
                }
                Step::Mark(mark) => {
                    let is_chosen = match mark {
                        Mark::Box(..) => chosen.is_some_and(|of| Some(of.node) == node),
                        Mark::Wire(k, ..) => chosen.is_some_and(|of| of.wires.contains(k)),
                        _ => false,
                    };
                    self.draw(mark, is_chosen);
                }
                Step::Out => {}
            }
        }
    }

    fn at(&self, point: &Point) -> Pos2 {
        self.view.of(self.place, *point)
    }

    fn rect(&self, of: &fugator::graph::Rect) -> Rect {
        let size = Vec2::new(of.width as f32, of.height as f32);
        let corner = Point { x: of.x, y: of.y };
        Rect::from_min_size(self.at(&corner), self.view.scale * size)
    }

    fn draw(&self, mark: &Mark, is_chosen: bool) {
        match mark {
            Mark::Box(at, corner, ink) | Mark::Plate(at, corner, ink) => {
                let (at, corner) = (self.rect(at), self.view.scale * *corner as f32);
                let round = CornerRadius::from(corner);
                let Inked { fill, stroke, dash } = self.inked(ink, is_chosen);
                let Some(dash) = dash else {
                    let kind = StrokeKind::Middle;
                    self.painter.rect(at, round, fill, stroke, kind);
                    return;
                };
                self.painter.rect_filled(at, round, fill);
                self.dashed(&around(at, corner), stroke, dash);
            }
            Mark::Dot(at, radius, ink) => {
                let radius = self.view.scale * *radius as f32;
                let Inked { fill, stroke, .. } = self.inked(ink, false);
                self.painter.circle(self.at(at), radius, fill, stroke);
            }
            Mark::Wire(_, way, ink) => {
                let (points, inked) = (self.along(way), self.inked(ink, is_chosen));
                match inked.dash {
                    Some(dash) => self.dashed(&points, inked.stroke, dash),
                    None => drop(self.painter.add(Shape::line(points, inked.stroke))),
                }
            }
            Mark::Word(word) => self.write(word),
        }
    }

    fn inked(&self, ink: &Ink, is_chosen: bool) -> Inked {
        let fill = ink.fill.map_or(Color32::TRANSPARENT, colour);
        let Some(line) = ink.line else {
            let (stroke, dash) = (Stroke::NONE, None);
            return Inked { fill, stroke, dash };
        };
        // Even from far away a line stays a line, and dashes do not run into each other.
        let scale = self.view.scale;
        let (width, of) = match is_chosen {
            true => ((scale * THICK as f32).max(1.5), CHOSEN),
            false => ((scale * line.width as f32).max(0.7), line.colour),
        };
        let dash = line.dash;
        Inked {
            fill,
            stroke: Stroke::new(width, colour(of)),
            dash: dash.map(|dash| dash.map(|of| scale.max(READABLE) * of as f32)),
        }
    }

    fn dashed(&self, points: &[Pos2], stroke: Stroke, [long, apart]: [f32; 2]) {
        let dashes = Shape::dashed_line(points, stroke, long, apart);
        let is_seen = |of: &Shape| of.visual_bounding_rect().intersects(self.place);
        self.painter.extend(dashes.into_iter().filter(is_seen));
    }

    fn along(&self, way: &Way) -> Vec<Pos2> {
        let mut points = vec![self.at(&way.from)];
        for piece in &way.pieces {
            let from = points[points.len() - 1];
            let (none, no_line) = (Color32::TRANSPARENT, Stroke::NONE);
            // Within a third of a point of the true way.
            let near = Some(0.3);
            match piece {
                Piece::To(to) => points.push(self.at(to)),
                Piece::Around(corner, to) => {
                    let of = [from, self.at(corner), self.at(to)];
                    let of = QuadraticBezierShape::from_points_stroke(of, false, none, no_line);
                    points.extend(of.flatten(near).into_iter().skip(1));
                }
                Piece::Curve(a, b, to) => {
                    let of = [from, self.at(a), self.at(b), self.at(to)];
                    let of = CubicBezierShape::from_points_stroke(of, false, none, no_line);
                    points.extend(of.flatten(near).into_iter().skip(1));
                }
            }
        }
        points
    }

    fn write(&self, word: &Word) {
        let Letters {
            colour: of,
            wide,
            bold,
            slanted,
        } = word.letters;
        let wide = self.view.scale * wide as f32;
        if wide < LEGIBLE {
            return;
        }
        // Each letter is as wide as the graph was laid out for, whatever font it is. A quarter of a point is fine enough,
        // and each size of the letters takes its place on the GPU.
        let size = (4.0 * wide / self.wide).round() / 4.0;
        let at = self.at(&word.at);
        let line = Rect::from_min_size(
            at - Vec2::new(0.0, size),
            Vec2::new(self.place.width(), 2.0 * size),
        );
        if !word.is_the_end && !line.intersects(self.place) {
            return;
        }
        let family = if bold {
            &self.bold
        } else {
            &FontFamily::Monospace
        };
        let format = TextFormat {
            font_id: FontId::new(size, family.clone()),
            color: colour(of),
            italics: slanted,
            ..TextFormat::default()
        };
        let job = LayoutJob::single_section(word.text.clone(), format);
        let galley = self.painter.layout_job(job);
        let Some(glyph) = galley.rows.first().and_then(|row| row.glyphs.first()) else {
            return;
        };
        let left = if word.is_the_end {
            galley.size().x
        } else {
            0.0
        };
        let at = at - Vec2::new(left, glyph.pos.y);
        self.painter.galley(at, galley, Color32::PLACEHOLDER);
    }
}

/// The line around a rectangle with round corners, closed.
fn around(at: Rect, corner: f32) -> Vec<Pos2> {
    let corner = corner.min(at.size().min_elem() / 2.0);
    let within = at.shrink(corner);
    let mut points = Vec::new();
    let corners = [
        within.left_top(),
        within.right_top(),
        within.right_bottom(),
        within.left_bottom(),
    ];
    for (k, middle) in corners.into_iter().enumerate() {
        // From the left side over the top, and so on around.
        for step in 0..=4 {
            let quarter = std::f32::consts::FRAC_PI_2;
            let angle = quarter * (2.0 + k as f32 + step as f32 / 4.0);
            points.push(middle + corner * Vec2::angled(angle));
        }
    }
    points.push(points[0]);
    points
}
