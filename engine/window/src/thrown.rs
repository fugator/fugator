//! What a projector throws: the picture of the program, or the surfaces that someone has laid on it, each where it goes.
//! It is plain data, so that a window with a thread of its own can draw it, too.

use std::sync::{Arc, Mutex, PoisonError};

use egui::epaint::{Mesh, Vertex};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2};
use fugator::mapping::{Point, Surface, Tiles};
use fugator::medium::Fit;
use fugator::picture::Format;
use fugator::touch::Place;

use crate::desk::{laid, place_on};
use crate::paint::PICTURE;

/// How many fields the test grid of a surface has across and down.
const FIELDS: usize = 8;
/// Into how many pieces each of its lines is cut.
const PIECES: usize = 32;

/// For how many places its triangles are kept: for the area, and for projectors that throw the same.
const PLACES: usize = 8;

/// The colours of the surfaces, one after the other.
const COLOURS: [Color32; 6] = [
    Color32::from_rgb(0x4c, 0x9d, 0xff),
    Color32::from_rgb(0xff, 0xb4, 0x5e),
    Color32::from_rgb(0x6f, 0xd3, 0x7a),
    Color32::from_rgb(0xff, 0x7a, 0xb8),
    Color32::from_rgb(0xb7, 0x9c, 0xf5),
    Color32::from_rgb(0x5f, 0xd6, 0xd6),
];

/// The colour of the surface with this number.
pub fn colour(k: usize) -> Color32 {
    COLOURS[k % COLOURS.len()]
}

/// The surfaces of an output, ready to be drawn.
#[derive(Clone, Debug, Default)]
pub struct Thrown {
    /// Without any one sees the picture as it is.
    faces: Arc<Vec<Tiles>>,
    /// In the place of the picture.
    grids: Option<Arc<Vec<Grid>>>,
    /// The point that one moves just now, which the test grid shows.
    held: Option<Point>,
    /// What was drawn of these surfaces last, for every copy of this.
    drawn: Arc<Mutex<Vec<Drawn>>>,
}

/// The triangles of all surfaces, as they lie at a place.
#[derive(Clone, Debug)]
struct Drawn {
    place: Rect,
    pixels_per_point: f32,
    meshes: Vec<Arc<Mesh>>,
}

/// The test grid of a surface.
#[derive(Clone, Debug)]
struct Grid {
    name: String,
    lines: Vec<Vec<Point>>,
    /// The line around it.
    edge: Vec<Point>,
    middle: Point,
}

impl Grid {
    fn of(surface: &Surface) -> Grid {
        let line = |from: Point, to: Point| {
            let at = |k: usize| {
                let part = k as f64 / PIECES as f64;
                surface.on_the_wall([0, 1].map(|k| from[k] + part * (to[k] - from[k])))
            };
            (0..=PIECES).map(at).collect::<Vec<_>>()
        };
        let mut lines = vec![line([0.0, 0.0], [1.0, 1.0]), line([1.0, 0.0], [0.0, 1.0])];
        for k in 1..FIELDS {
            let at = k as f64 / FIELDS as f64;
            lines.push(line([at, 0.0], [at, 1.0]));
            lines.push(line([0.0, at], [1.0, at]));
        }
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let sides = (0..4).flat_map(|k| line(corners[k], corners[(k + 1) % 4]));
        Grid {
            name: surface.name.clone(),
            lines,
            edge: sides.collect(),
            middle: surface.on_the_wall([0.5, 0.5]),
        }
    }
}

impl Thrown {
    /// These surfaces, that in front last, with their test grid in the place of the picture or without it. Without a surface
    /// the grid says the name of the projector.
    pub fn of(name: &str, surfaces: &[Surface], has_a_grid: bool, held: Option<Point>) -> Thrown {
        let grids = has_a_grid.then(|| match surfaces {
            [] => vec![Grid::of(&Surface::whole(name.to_string()))],
            some => some.iter().map(Grid::of).collect(),
        });
        Thrown {
            faces: Arc::new(surfaces.iter().map(Surface::tiles).collect()),
            grids: grids.map(Arc::new),
            held: held.filter(|_| has_a_grid),
            drawn: Arc::default(),
        }
    }

    /// The same without its test grid, as where `Panic` keeps all black.
    pub fn without_a_grid(&self) -> Thrown {
        Thrown {
            grids: None,
            held: None,
            ..self.clone()
        }
    }

    /// Whether one sees the picture as it is.
    pub fn is_plain(&self) -> bool {
        self.faces.is_empty() && !self.has_a_grid()
    }

    pub fn has_a_grid(&self) -> bool {
        self.grids.is_some()
    }

    /// Where the picture stands by itself in this place: as its output says (DEVICE-71). A mapping says by itself where it
    /// goes, and is counted from where it lies as a whole. So what one has measured on the wall stays there if the program
    /// says something else.
    pub fn stands(&self, of: Format, place: Rect, pixels_per_point: f32) -> Rect {
        let fit = if self.is_plain() {
            of.fit
        } else {
            Fit::Contain
        };
        laid(Format { fit, ..of }, place, pixels_per_point)
    }

    /// Draws it. Here lies the picture by itself; a surface can reach beyond that, as far as the painter draws.
    pub fn paint(&self, painter: &Painter, place: Rect) {
        let on = |at: Point| on(place, at);
        if let Some(grids) = &self.grids {
            for (k, grid) in grids.iter().enumerate() {
                let points = |of: &[Point]| of.iter().map(|at| on(*at)).collect::<Vec<_>>();
                let thin = Stroke::new(1.0, Color32::GRAY);
                for line in &grid.lines {
                    painter.add(Shape::line(points(line), thin));
                }
                let around = Stroke::new(3.0, colour(k));
                painter.add(Shape::closed_line(points(&grid.edge), around));
                let letters = FontId::proportional((0.05 * place.height()).clamp(10.0, 60.0));
                let middle = Align2::CENTER_CENTER;
                let says = painter.layout_no_wrap(grid.name.clone(), letters, Color32::WHITE);
                let stands = middle.anchor_size(on(grid.middle), says.size());
                painter.rect_filled(stands.expand(2.0), 0.0, Color32::BLACK);
                painter.galley(stands.min, says, Color32::WHITE);
            }
            if let Some(held) = self.held {
                let (at, line) = (on(held), Stroke::new(1.0, Color32::WHITE));
                let far = 0.05 * place.height();
                for way in [Vec2::X, Vec2::Y] {
                    painter.line_segment([at - far * way, at + far * way], line);
                }
                painter.circle_stroke(at, 0.4 * far, line);
            }
            return;
        }
        if self.faces.is_empty() {
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(PICTURE, place, whole, Color32::WHITE);
        }
        for mesh in self.meshes(place, painter.pixels_per_point()) {
            painter.add(mesh);
        }
    }

    /// The triangles of all surfaces. They are worked out once for a place: many surfaces with fine grids have a hundred
    /// thousand, and mostly nobody moves one.
    fn meshes(&self, place: Rect, pixels_per_point: f32) -> Vec<Arc<Mesh>> {
        let mut drawn = self.drawn.lock().unwrap_or_else(PoisonError::into_inner);
        let is_it = |of: &Drawn| of.place == place && of.pixels_per_point == pixels_per_point;
        if let Some(of) = drawn.iter().find(|of| is_it(of)) {
            return of.meshes.clone();
        }
        let faces = self.faces.iter();
        let meshes = faces.map(|of| Arc::new(mesh(of, place, pixels_per_point)));
        let meshes: Vec<_> = meshes.collect();
        if drawn.len() == PLACES {
            drawn.remove(0);
        }
        drawn.push(Drawn {
            place,
            pixels_per_point,
            meshes: meshes.clone(),
        });
        meshes
    }

    /// Whether the surface with this number lies at this place of the wall, also below others.
    pub fn lies_at(&self, surface: usize, at: Point) -> bool {
        let tiles = self.faces.get(surface);
        tiles.is_some_and(|of| of.back(at).is_some())
    }

    /// Whether this shows the same as the other one, which was this before nothing changed.
    pub fn is(&self, other: &Thrown) -> bool {
        let grids = match (&self.grids, &other.grids) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        grids && Arc::ptr_eq(&self.faces, &other.faces) && self.held == other.held
    }

    /// Where a place of a window lies on the picture of this size that stands there by itself; none where the wall shows
    /// nothing of it.
    pub fn place_on(&self, stands: Rect, size: [u32; 2], at: Pos2) -> Option<Place> {
        if self.is_plain() {
            return Some(place_on(stands, size, at));
        }
        let at = (at - stands.min) / stands.size();
        let [x, y] = self.back([at.x, at.y].map(f64::from))?;
        let at = [x * f64::from(size[0]), y * f64::from(size[1])];
        Some(Place { at, size })
    }

    /// The place of the picture that is seen at this place of the wall, both counted from 0 to 1; none where there is
    /// none, or a test grid.
    pub fn back(&self, at: Point) -> Option<Point> {
        if self.has_a_grid() {
            return None;
        }
        match self.faces.as_slice() {
            [] => Some(at),
            some => some.iter().rev().find_map(|of| of.back(at)),
        }
    }
}

/// Where a place from 0 to 1 lies in the window.
pub(crate) fn on(place: Rect, [x, y]: Point) -> Pos2 {
    place.min + Vec2::new(x as f32, y as f32) * place.size()
}

/// The triangles of a surface. Around them lies a seam as wide as a pixel in which it fades, so that a slanted edge has no
/// steps. It lies outside, so that nothing is to be seen between two surfaces that meet. Where a side is soft, what lies
/// behind the surface shines through, and beside it black, over which another projector shines.
fn mesh(tiles: &Tiles, place: Rect, pixels_per_point: f32) -> Mesh {
    let vertex = |([to, from], signal): ([Point; 2], f32)| {
        let signal = (255.0 * signal).round() as u8;
        Vertex {
            pos: on(place, to),
            uv: pos2(from[0] as f32, from[1] as f32),
            color: Color32::from_rgba_premultiplied(signal, signal, signal, signal),
        }
    };
    let mut mesh = Mesh::with_texture(PICTURE);
    let points = tiles.points.iter().copied();
    let points = points.zip(tiles.signals.iter().copied());
    mesh.vertices = points.map(vertex).collect();
    let triangles = tiles.triangles().flatten();
    mesh.indices = triangles.map(|k| k as u32).collect();
    let edge = tiles.edge();
    let at = |k: usize| mesh.vertices[edge[k % edge.len()]].pos;
    let area: f32 = (0..edge.len())
        .map(|k| (at(k).x * at(k + 1).y) - (at(k + 1).x * at(k).y))
        .sum();
    let outwards = |k: usize| {
        let along = (at(k + 1) - at(k)).normalized();
        area.signum() * Vec2::new(along.y, -along.x)
    };
    let seam = (0..edge.len()).map(|k| {
        let (before, behind) = (outwards(k + edge.len() - 1), outwards(k));
        let way = (before + behind).normalized();
        // At a sharp corner it does not go out farther than this.
        let far = 1.0 / way.dot(behind).max(0.5);
        Vertex {
            pos: at(k) + far * way / pixels_per_point,
            color: Color32::TRANSPARENT,
            ..mesh.vertices[edge[k]]
        }
    });
    let seam: Vec<Vertex> = seam.collect();
    let first = mesh.vertices.len() as u32;
    mesh.vertices.extend(seam);
    for k in 0..edge.len() {
        let next = (k + 1) % edge.len();
        let [a, b] = [k, next].map(|k| edge[k] as u32);
        let [c, d] = [k, next].map(|k| first + k as u32);
        mesh.indices.extend([a, b, c, b, d, c]);
    }
    mesh
}
