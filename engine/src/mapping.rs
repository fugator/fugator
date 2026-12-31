//! Projection mapping: which part of a picture goes where on what a projector throws. It is measured where the projector
//! stands, so a file beside the program keeps it, `show.mapping.json` for `show.fuga`: no value and no finding of the
//! program depends on it (ADR-0196).
//!
//! A [`Surface`] has four corners in the picture and four on the wall. In between it goes as a plane does that a projector
//! hits from the side: straight lines stay straight, and what is farther away becomes smaller. One that is bent has a grid
//! on it whose points one moves by themselves. They are moved within the surface, before that lies in its corners, so
//! that a corner takes along what one has bent before.
//!
//! Where several projectors throw one picture, each has surfaces of its own, by the name of a [`Beam`]. Where two overlap,
//! their surfaces have soft edges: at each side a stretch in which the light goes from nothing to all of it, so that both
//! together are as bright as one (ADR-0197).
//!
//! All places are counted from 0 to 1 across and down, on the wall as the picture would lie there by itself, as a whole. So
//! a surface that takes all of the picture and was not moved changes nothing. What lies beyond 0 and 1 on the wall is still
//! to be seen, where the projector reaches farther than the picture. A mapping says by itself where the picture goes, so
//! the `:fit` of its output (RASTER-27) moves nothing of it.

use std::collections::BTreeMap;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::files::{told, writes_whole};
use crate::json::Json;

/// Across and down.
pub type Point = [f64; 2];

/// How many cells a grid has at most, across and down.
pub const CELLS: usize = 16;

/// No place on the wall is farther out than this.
const FARTHEST: f64 = 4.0;
/// How far a point of the grid is moved at most, as a part of the surface.
const BENT: f64 = 1.0;
/// How large each corner is at least: twice the area of the triangle that it makes with those beside it.
const LEAST: f64 = 1e-5;
/// Places are kept to a millionth, much finer than any projector shows.
const FINE: f64 = 1e6;
/// How far a triangle may be off from what it stands for, as a part of the picture.
const OFF: f64 = 1e-4;
/// The most and, for a cell of one that is bent, the least pieces that triangles divide it into.
const MOST: usize = 128;
const PER_CELL: usize = 8;
/// How near a place of a surface comes at least to the one who looks, as a part of how near its corners come.
const NEAREST: f64 = 0.05;

/// The most pieces of a surface that lie across a soft edge, as many as nobody sees that each one is straight.
const SOFT: usize = 24;
/// What a projector makes of a signal, as a power: twice the signal is this power of two times the light.
pub const CURVE: f64 = 2.2;
/// From where to where that goes.
pub const CURVES: [f64; 2] = [1.0, 4.0];

/// What one projector throws: the picture of an output, and of those that throw that one the how manieth it is, from 1 on.
/// Each has a mapping of its own under the name that this is written as: `wand`, `wand 2`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Beam {
    pub output: String,
    pub number: usize,
}

impl Beam {
    pub fn of(output: &str) -> Beam {
        Beam {
            output: output.to_string(),
            number: 1,
        }
    }

    /// The one that is written so. No name of an output holds a space.
    pub fn read(name: &str) -> Beam {
        let numbered = name.rsplit_once(' ').and_then(|(output, number)| {
            let number = number.parse().ok().filter(|of| *of > 1)?;
            let output = output.to_string();
            Some(Beam { output, number })
        });
        numbered.unwrap_or_else(|| Beam::of(name))
    }
}

impl fmt::Display for Beam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.number {
            1 => f.write_str(&self.output),
            number => write!(f, "{} {number}", self.output),
        }
    }
}

/// The two sides of a mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The picture that the program gives.
    Picture,
    /// What the projector throws.
    Wall,
}

/// A part of the picture, and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub name: String,
    /// Its corners in the picture: the upper left one, and on with the clock.
    from: [Point; 4],
    /// The same corners on the wall.
    to: [Point; 4],
    /// How many cells its grid has across and down.
    cells: [usize; 2],
    /// How far each point of the grid is moved, row by row, where the surface goes from 0 to 1. Its corners never are.
    bends: Vec<Point>,
    /// How wide each side is soft, as a part of the surface: the upper one, and on with the clock.
    soft: [f64; 4],
    /// The curve of the projector ([`CURVE`]), by which the light in a soft side goes.
    curve: f64,
}

/// The surfaces of each [`Beam`], by its name. Those behind lie over those before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mapping {
    outputs: BTreeMap<String, Vec<Surface>>,
}

/// A surface as triangles are to draw it: points in rows, each with its place on the wall and in the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Tiles {
    /// How many pieces lie between the points, across and down.
    pub pieces: [usize; 2],
    pub points: Vec<[Point; 2]>,
    /// How much of the picture's signal is thrown at each of them, from 0 to 1.
    pub signals: Vec<f32>,
}

/// Where the mapping of a program is kept: in a file beside it.
pub fn beside(program: &Path) -> PathBuf {
    program.with_extension("mapping.json")
}

/// The square from 0 to 1 as a plane that lies in these corners.
#[derive(Clone, Copy, Debug)]
struct Plane([[f64; 3]; 3]);

impl Plane {
    fn of([a, b, c, d]: [Point; 4]) -> Plane {
        let less = |a: Point, b: Point| [a[0] - b[0], a[1] - b[1]];
        let (right, down) = (less(b, c), less(d, c));
        let sum = [a[0] - b[0] + c[0] - d[0], a[1] - b[1] + c[1] - d[1]];
        let area = right[0] * down[1] - down[0] * right[1];
        let g = (sum[0] * down[1] - down[0] * sum[1]) / area;
        let h = (right[0] * sum[1] - sum[0] * right[1]) / area;
        let row = |k: usize| [b[k] - a[k] + g * b[k], d[k] - a[k] + h * d[k], a[k]];
        Plane([row(0), row(1), [g, h, 1.0]])
    }

    /// The way back.
    fn back(&self) -> Plane {
        let of = &self.0;
        let minor = |r: usize, c: usize| {
            let ([r0, r1], [c0, c1]) = ([(r + 1) % 3, (r + 2) % 3], [(c + 1) % 3, (c + 2) % 3]);
            of[r0][c0] * of[r1][c1] - of[r0][c1] * of[r1][c0]
        };
        // How large it is does not matter, as each place is divided, but which sign it has does.
        let sign = (0..3).map(|c| of[0][c] * minor(0, c)).sum::<f64>().signum();
        Plane([0, 1, 2].map(|r| [0, 1, 2].map(|c| sign * minor(c, r))))
    }

    /// How far away a place is, against the first corner.
    fn depth(&self, [x, y]: Point) -> f64 {
        let [g, h, i] = self.0[2];
        g * x + h * y + i
    }

    fn at(&self, [x, y]: Point) -> Point {
        // A place behind the one who looks has none; it goes as far out as there is one.
        let depth = self.depth([x, y]).max(1e-9);
        [0, 1].map(|k| {
            let [a, b, c] = self.0[k];
            (a * x + b * y + c) / depth
        })
    }

    /// By how much its farthest corner is farther away than its nearest one, as a factor.
    fn slant(&self) -> f64 {
        let depths = SQUARE.map(|at| self.depth(at));
        let most = depths.into_iter().fold(f64::MIN, f64::max);
        most / depths.into_iter().fold(f64::MAX, f64::min).max(1e-9)
    }
}

const SQUARE: [Point; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// Whether these corners go around without a dent, in either direction. Only then a plane lies in them.
fn is_whole(corners: &[Point; 4]) -> bool {
    let turn = |k: usize| {
        let [a, b, c] = [0, 1, 2].map(|of| corners[(k + of) % 4]);
        (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
    };
    let turns = [0, 1, 2, 3].map(turn);
    turns.iter().all(|of| *of > LEAST) || turns.iter().all(|of| *of < -LEAST)
}

fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

fn finer(of: f64) -> f64 {
    // Nothing is to be written as `-0`.
    (of * FINE).round() / FINE + 0.0
}

fn finely(at: Point) -> Point {
    at.map(finer)
}

fn within(at: Point, least: f64, most: f64) -> Point {
    finely(at.map(|of| of.clamp(least, most)))
}

/// How much each of four numbers in a row counts between the two in the middle, so that the line through them has no kink.
fn weights(t: f64) -> [f64; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [
        (2.0 * t2 - t - t3) / 2.0,
        (3.0 * t3 - 5.0 * t2 + 2.0) / 2.0,
        (t + 4.0 * t2 - 3.0 * t3) / 2.0,
        (t3 - t2) / 2.0,
    ]
}

impl Surface {
    /// One that takes all of the picture and leaves it where it is.
    pub fn whole(name: String) -> Surface {
        Surface::of(name, SQUARE)
    }

    /// One that takes the middle of the picture and leaves that where it is.
    pub fn middle(name: String) -> Surface {
        Surface::of(name, SQUARE.map(|at| at.map(|of| 0.3 + 0.4 * of)))
    }

    fn of(name: String, corners: [Point; 4]) -> Surface {
        Surface {
            name,
            from: corners,
            to: corners,
            cells: [1, 1],
            bends: vec![[0.0; 2]; 4],
            soft: [0.0; 4],
            curve: CURVE,
        }
    }

    /// How wide each side is soft, as a part of the surface: the upper one, and on with the clock.
    pub fn soft(&self) -> [f64; 4] {
        self.soft
    }

    pub fn is_soft(&mut self, soft: [f64; 4]) {
        self.soft = soft.map(|of| finer(of.clamp(0.0, 1.0)));
    }

    /// The curve of the projector.
    pub fn curve(&self) -> f64 {
        self.curve
    }

    pub fn is_curved(&mut self, curve: f64) {
        self.curve = finer(curve.clamp(CURVES[0], CURVES[1]));
    }

    /// How much light it has at a place within it, from 0 to 1. The light of two whose soft sides lie over each other from
    /// end to end is 1 together.
    pub fn light(&self, [x, y]: Point) -> f64 {
        let [above, right, below, left] = self.soft;
        let sides = [(y, above), (1.0 - x, right), (1.0 - y, below), (x, left)];
        let light = |(far, wide): (f64, f64)| match wide > 0.0 {
            true => {
                let t = (far / wide).clamp(0.0, 1.0);
                // Without a kink at either end, as the eye finds one also where the light hardly changes.
                t * t * (3.0 - 2.0 * t)
            }
            false => 1.0,
        };
        sides.into_iter().map(light).product()
    }

    /// Lays all of these surfaces side by side over the picture of this size, each on the whole of its projector, whose
    /// screen has that size, as far as the picture reaches there. Each overlaps the next by this part of itself, and is soft
    /// there.
    pub fn side_by_side(picture: [u32; 2], screens: &[[u32; 2]], overlap: f64) -> Vec<Surface> {
        let overlap = overlap.clamp(0.0, 0.5);
        let count = screens.len() as f64;
        // How wide the picture is, counted in parts.
        let all = count - (count - 1.0) * overlap;
        let slim = |[width, height]: [u32; 2]| f64::from(width.max(1)) / f64::from(height.max(1));
        let picture = slim(picture);
        let parts = screens.iter().enumerate().map(|(k, screen)| {
            let first = k as f64 * (1.0 - overlap) / all;
            let part = picture / all / slim(*screen);
            let whole = picture / slim(*screen);
            // As much of the screen as something takes that is by so much wider than it, and as the picture does by itself.
            let fits = |of: f64| [of.min(1.0), of.recip().min(1.0)];
            let ([w, h], [by_itself, high]) = (fits(part), fits(whole));
            let half = [w / by_itself / 2.0, h / high / 2.0];
            let mut surface = Surface::whole((k + 1).to_string());
            let from = SQUARE.map(|[x, y]| finely([first + x / all, y]));
            let to = SQUARE.map(|at| {
                let at = [0, 1].map(|k| 0.5 + (2.0 * at[k] - 1.0) * half[k]);
                within_side(Side::Wall, at)
            });
            surface.lies_in(Side::Picture, from);
            surface.lies_in(Side::Wall, to);
            let side = |is_there: bool| if is_there { overlap } else { 0.0 };
            surface.is_soft([0.0, side(k + 1 < screens.len()), 0.0, side(k > 0)]);
            surface
        });
        parts.collect()
    }

    /// How wide each of its sides has to be soft, so that it goes over into that surface of another projector, whose part of
    /// the picture lies partly over its own. None of its sides is where that one lies elsewhere or ends within it.
    fn overlaps(&self, other: &Surface) -> [f64; 4] {
        let reach = |of: &Surface, k: usize| {
            let at = of.from.map(|at| at[k]);
            let first = at.into_iter().fold(f64::MAX, f64::min);
            [first, at.into_iter().fold(f64::MIN, f64::max)]
        };
        [0, 1, 2, 3].map(|side| {
            let (a, b) = (self.from[side], self.from[(side + 1) % 4]);
            // The side runs along this axis of the picture, and lies across the other one.
            let across = usize::from((a[0] - b[0]).abs() > (a[1] - b[1]).abs());
            let [own, there] = [self, other].map(|of| reach(of, across));
            let [beside, along] = [self, other].map(|of| reach(of, 1 - across));
            let shared = beside[1].min(along[1]) - beside[0].max(along[0]);
            if shared <= 0.0 {
                return 0.0;
            }
            let at = (a[across] + b[across]) / 2.0;
            let is_first = at - own[0] < own[1] - at;
            let wide = match is_first {
                true if there[0] < own[0] && there[1] < own[1] => there[1] - own[0],
                false if there[1] > own[1] && there[0] > own[0] => own[1] - there[0],
                _ => 0.0,
            };
            wide.max(0.0) / (own[1] - own[0])
        })
    }

    pub fn cells(&self) -> [usize; 2] {
        self.cells
    }

    /// The corners on one side, the upper left one of the surface first, and on with the clock.
    pub fn corners(&self, side: Side) -> [Point; 4] {
        match side {
            Side::Picture => self.from,
            Side::Wall => self.to,
        }
    }

    /// The points that one can move on one side: in the picture its corners, on the wall all of its grid, row by row.
    pub fn points(&self, side: Side) -> Vec<Point> {
        match side {
            Side::Picture => self.from.to_vec(),
            Side::Wall => {
                let plane = Plane::of(self.to);
                let points = (0..self.bends.len()).map(|k| self.point(&plane, k));
                points.collect()
            }
        }
    }

    fn point(&self, plane: &Plane, k: usize) -> Point {
        plane.at(plus(self.even(k), self.bends[k]))
    }

    /// Where a point of the grid lies in the surface as long as nobody moves it.
    fn even(&self, k: usize) -> Point {
        let [across, down] = self.cells;
        let (row, column) = (k / (across + 1), k % (across + 1));
        [column as f64 / across as f64, row as f64 / down as f64]
    }

    /// Which corner a point of the grid is.
    fn corner(&self, k: usize) -> Option<usize> {
        SQUARE.iter().position(|corner| *corner == self.even(k))
    }

    /// Puts a point there, and says whether it can lie there. Where not, or where there is no such point, all stays.
    pub fn puts(&mut self, side: Side, k: usize, at: Point) -> bool {
        let corner = match side {
            Side::Picture => Some(k).filter(|k| *k < 4),
            Side::Wall if k < self.bends.len() => self.corner(k),
            Side::Wall => return false,
        };
        if at.iter().any(|of| !of.is_finite()) {
            return false;
        }
        let Some(corner) = corner else {
            if side == Side::Picture {
                return false;
            }
            let (there, even) = (Plane::of(self.to).back().at(at), self.even(k));
            let bend = [there[0] - even[0], there[1] - even[1]];
            let before = std::mem::replace(&mut self.bends[k], within(bend, -BENT, BENT));
            let is_ahead = self.is_ahead();
            if !is_ahead {
                self.bends[k] = before;
            }
            return is_ahead;
        };
        let mut corners = self.corners(side);
        corners[corner] = within_side(side, at);
        self.lies_in(side, corners)
    }

    /// Moves all of it on one side, in the picture no farther than to its edge.
    pub fn moves(&mut self, side: Side, by: Point) -> bool {
        if by.iter().any(|of| !of.is_finite()) {
            return false;
        }
        let corners = self.corners(side);
        let by = [0, 1].map(|k| {
            let [least, most] = reach(side);
            let of = corners.map(|at| at[k]);
            let first = of.into_iter().fold(f64::MAX, f64::min);
            let last = of.into_iter().fold(f64::MIN, f64::max);
            by[k].min(most - last).max(least - first)
        });
        self.lies_in(side, corners.map(|at| within_side(side, plus(at, by))))
    }

    fn lies_in(&mut self, side: Side, corners: [Point; 4]) -> bool {
        if !is_whole(&corners) {
            return false;
        }
        match side {
            Side::Picture => self.from = corners,
            Side::Wall => {
                let before = std::mem::replace(&mut self.to, corners);
                if !self.is_ahead() {
                    self.to = before;
                    return false;
                }
            }
        }
        true
    }

    /// Whether all of it lies before the one who looks. What is bent outwards at a side that comes near could go past
    /// them, where no place on the wall is.
    fn is_ahead(&self) -> bool {
        if !self.is_bent() {
            return true;
        }
        let plane = Plane::of(self.to);
        let corners = SQUARE.map(|at| plane.depth(at));
        let least = NEAREST * corners.into_iter().fold(f64::MAX, f64::min);
        let mut places = evenly(self.cells.map(|of| of * PER_CELL));
        places.all(|at| plane.depth(plus(at, self.bend(at))) >= least)
    }

    /// Turns what is seen on it by a quarter, with the clock. An edge stays as soft as it is, wherever it comes to lie.
    pub fn turns(&mut self) {
        self.from.rotate_right(1);
        self.soft.rotate_right(1);
    }

    /// Shows its picture as a mirror does, left as right.
    pub fn mirrors(&mut self) {
        self.from.swap(0, 1);
        self.from.swap(2, 3);
        self.soft.swap(1, 3);
    }

    /// Gives it a grid with so many cells across and down. It stays bent as it was, as far as that many points can say it;
    /// where that would lead past the one who looks, it keeps the grid it has.
    pub fn is_divided(&mut self, cells: [usize; 2]) {
        let cells = cells.map(|of| of.clamp(1, CELLS));
        if cells == self.cells {
            return;
        }
        let before = self.clone();
        self.cells = cells;
        self.bends.clear();
        let points = (cells[0] + 1) * (cells[1] + 1);
        let bends = (0..points).map(|k| match self.corner(k) {
            Some(_) => [0.0; 2],
            None => within(before.bend(self.even(k)), -BENT, BENT),
        });
        self.bends = bends.collect();
        if !self.is_ahead() {
            *self = before;
        }
    }

    /// Whether a point of its grid was moved.
    pub fn is_bent(&self) -> bool {
        self.bends.iter().any(|of| *of != [0.0; 2])
    }

    /// Lets it lie flat in its corners again.
    pub fn is_flat_again(&mut self) {
        self.bends.fill([0.0; 2]);
    }

    /// How far it is moved at a place within it: a smooth face through what the points of the grid say.
    fn bend(&self, at: Point) -> Point {
        if !self.is_bent() {
            return [0.0; 2];
        }
        let cell = |k: usize| {
            let of = at[k].clamp(0.0, 1.0) * self.cells[k] as f64;
            let first = (of as usize).min(self.cells[k] - 1);
            (first as isize, weights(of - first as f64))
        };
        let ((column, across), (row, down)) = (cell(0), cell(1));
        let mut out = [0.0; 2];
        for (j, down) in (-1..).zip(down) {
            for (i, across) in (-1..).zip(across) {
                let of = self.beyond(column + i, row + j);
                out = plus(out, of.map(|of| of * across * down));
            }
        }
        out
    }

    /// How far a point is moved; one beyond the edge goes on as the two before it.
    fn beyond(&self, column: isize, row: isize) -> Point {
        let on = |last: isize, k: isize| match k {
            k if k < 0 => Some((0, 1)),
            k if k > last => Some((last, last - 1)),
            _ => None,
        };
        let go = |a: Point, b: Point| [2.0 * a[0] - b[0], 2.0 * a[1] - b[1]];
        let [across, down] = self.cells.map(|of| of as isize);
        if let Some((edge, before)) = on(across, column) {
            return go(self.beyond(edge, row), self.beyond(before, row));
        }
        if let Some((edge, before)) = on(down, row) {
            return go(self.beyond(column, edge), self.beyond(column, before));
        }
        self.bends[(row * (across + 1) + column) as usize]
    }

    /// Where a place within the surface, from 0 to 1 across and down, lies on the wall.
    pub fn on_the_wall(&self, at: Point) -> Point {
        Plane::of(self.to).at(plus(at, self.bend(at)))
    }

    /// The surface in pieces so small that nobody sees that each one is flat.
    pub fn tiles(&self) -> Tiles {
        let (from, to) = (Plane::of(self.from), Plane::of(self.to));
        let slant = from.slant() * to.slant();
        // By so much the middle of a piece is off where its ends are right.
        let least = (slant * (slant - 1.0) / 4.0 / OFF).sqrt().ceil();
        let least = least.clamp(1.0, MOST as f64) as usize;
        let pieces = self.cells.map(|cells| match self.is_bent() {
            // A point of the grid is always one of theirs.
            true => cells * least.div_ceil(cells).max(PER_CELL),
            false => least,
        });
        let [above, right, below, left] = self.soft;
        let across = with_soft_sides(pieces[0], left, right);
        let down = with_soft_sides(pieces[1], above, below);
        let places = down.iter().flat_map(|y| across.iter().map(|x| [*x, *y]));
        let places: Vec<Point> = places.collect();
        let signal = |at: &Point| self.light(*at).powf(self.curve.recip()) as f32;
        let points = places
            .iter()
            .map(|&at| [to.at(plus(at, self.bend(at))), from.at(at)]);
        Tiles {
            pieces: [across.len() - 1, down.len() - 1],
            points: points.collect(),
            signals: places.iter().map(signal).collect(),
        }
    }

    fn json(&self) -> Json {
        let points =
            |of: &[Point]| Json::list(of, |at| Json::list(at, |of| Json::Number(of.to_string())));
        let number = |of: f64| Json::Number(of.to_string());
        let mut all = vec![
            ("name", Json::from(self.name.as_str())),
            ("from", points(&self.from)),
            ("to", points(&self.to)),
            ("cells", Json::list(self.cells, |of| Json::Int(of as i64))),
            ("bends", points(&self.bends)),
        ];
        // A file without them says what it has always said.
        if self.soft != [0.0; 4] {
            all.push(("soft", Json::list(self.soft, number)));
        }
        if self.curve != CURVE {
            all.push(("curve", number(self.curve)));
        }
        Json::object(all)
    }

    fn read(of: &Json) -> Option<Surface> {
        let points = |name: &str, least: f64, most: f64| -> Option<Vec<Point>> {
            let points = of.get(name)?.items()?.iter().map(|at| {
                let [x, y] = at.items()? else {
                    return None;
                };
                let at = [number(x)?, number(y)?];
                let is_there = at.iter().all(|of| (least..=most).contains(of));
                is_there.then(|| finely(at))
            });
            points.collect()
        };
        let corners = |name: &str, [least, most]: [f64; 2]| {
            let corners: [Point; 4] = points(name, least, most)?.try_into().ok()?;
            is_whole(&corners).then_some(corners)
        };
        let [across, down] = of.get("cells")?.items()? else {
            return None;
        };
        let cells = |of: &Json| {
            usize::try_from(of.int()?)
                .ok()
                .filter(|of| (1..=CELLS).contains(of))
        };
        let soft = match of.get("soft") {
            Some(soft) => {
                let soft: Option<Vec<f64>> = soft.items()?.iter().map(number).collect();
                let soft: [f64; 4] = soft?.try_into().ok()?;
                let is_part = soft.iter().all(|of| (0.0..=1.0).contains(of));
                is_part.then_some(soft.map(finer))?
            }
            None => [0.0; 4],
        };
        let curve = of.get("curve").map_or(Some(CURVE), number)?;
        let curve = Some(curve).filter(|of| (CURVES[0]..=CURVES[1]).contains(of))?;
        let surface = Surface {
            name: of.get("name")?.text()?.to_string(),
            from: corners("from", reach(Side::Picture))?,
            to: corners("to", reach(Side::Wall))?,
            cells: [cells(across)?, cells(down)?],
            bends: points("bends", -BENT, BENT)?,
            soft,
            curve: finer(curve),
        };
        let points = (surface.cells[0] + 1) * (surface.cells[1] + 1);
        let is_one = surface.bends.len() == points
            && (0..points).all(|k| surface.corner(k).is_none() || surface.bends[k] == [0.0; 2]);
        (is_one && surface.is_ahead()).then_some(surface)
    }
}

/// The places from 0 to 1 at the corners of so many pieces across and down, row by row.
fn evenly([across, down]: [usize; 2]) -> impl Iterator<Item = Point> {
    (0..=down).flat_map(move |row| {
        (0..=across).map(move |column| [column as f64 / across as f64, row as f64 / down as f64])
    })
}

/// The places from 0 to 1 at the ends of so many pieces, and as many more as the soft sides need, which are so wide.
fn with_soft_sides(pieces: usize, first: f64, last: f64) -> Vec<f64> {
    let part = |k: usize, of: usize| k as f64 / of as f64;
    let mut at: Vec<f64> = (0..=pieces).map(|k| part(k, pieces)).collect();
    for (wide, is_last) in [(first, false), (last, true)] {
        if wide > 0.0 {
            let soft = (1..=SOFT).map(|k| wide * part(k, SOFT));
            at.extend(soft.map(|of| if is_last { 1.0 - of } else { of }));
        }
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|b, a| *b - *a < 1.0 / FINE);
    // What is as near to the end as that is the end.
    if let Some(last) = at.last_mut() {
        *last = 1.0;
    }
    at
}

/// From where to where a corner can lie on this side.
fn reach(side: Side) -> [f64; 2] {
    match side {
        Side::Picture => [0.0, 1.0],
        Side::Wall => [-FARTHEST, 1.0 + FARTHEST],
    }
}

fn within_side(side: Side, at: Point) -> Point {
    let [least, most] = reach(side);
    within(at, least, most)
}

fn number(of: &Json) -> Option<f64> {
    match of {
        Json::Int(n) => Some(*n as f64),
        Json::Number(text) => text.parse().ok(),
        _ => None,
    }
}

impl Tiles {
    /// The corners of the triangles, by the number of their points: two triangles for each piece.
    pub fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + use<> {
        let [across, down] = self.pieces;
        let row = across + 1;
        (0..down).flat_map(move |j| {
            (0..across).flat_map(move |i| {
                let k = j * row + i;
                [[k, k + 1, k + row], [k + 1, k + row + 1, k + row]]
            })
        })
    }

    /// The points at the edge, once around with the clock.
    pub fn edge(&self) -> Vec<usize> {
        let [across, down] = self.pieces;
        let row = across + 1;
        let above = 0..across;
        let right = (0..down).map(|j| j * row + across);
        let below = (1..=across).rev().map(|i| down * row + i);
        let left = (1..=down).rev().map(|j| j * row);
        above.chain(right).chain(below).chain(left).collect()
    }

    /// The place in the picture that is seen at this place of the wall; none beside the surface.
    pub fn back(&self, at: Point) -> Option<Point> {
        let of = |[a, b, c]: [usize; 3]| {
            let [a, b, c] = [a, b, c].map(|k| self.points[k]);
            let side = |a: Point, b: Point, at: Point| {
                (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0])
            };
            let all = side(a[0], b[0], c[0]);
            let parts = [
                side(b[0], c[0], at) / all,
                side(c[0], a[0], at) / all,
                side(a[0], b[0], at) / all,
            ];
            let is_there = all != 0.0 && parts.iter().all(|of| *of >= -1e-9);
            let seen = |k: usize| parts[0] * a[1][k] + parts[1] * b[1][k] + parts[2] * c[1][k];
            is_there.then(|| [seen(0), seen(1)])
        };
        // Where it folds over itself, what is drawn last is what one sees.
        self.triangles().filter_map(of).last()
    }
}

impl Mapping {
    /// What a file keeps: nothing at all where there is no such file, and an error where nobody can read it or what it
    /// says.
    pub fn of(file: &Path) -> Result<Mapping, String> {
        match std::fs::read_to_string(file) {
            Ok(text) => Mapping::read(&text)
                .ok_or_else(|| format!("{}: this says no surfaces of a mapping", file.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Mapping::default()),
            Err(e) => Err(told(file, &e)),
        }
    }

    /// Keeps it in a file. Where there is no surface, there is none.
    pub fn keep(&self, file: &Path) -> Result<(), String> {
        let is_empty = self.outputs.is_empty();
        let kept = match is_empty {
            false => writes_whole(file, self.text()),
            true => std::fs::remove_file(file),
        };
        match kept {
            Err(e) if !(is_empty && e.kind() == ErrorKind::NotFound) => Err(told(file, &e)),
            _ => Ok(()),
        }
    }

    /// The surfaces of an output, that in front last.
    pub fn surfaces(&self, output: &str) -> &[Surface] {
        self.outputs.get(output).map_or(&[], Vec::as_slice)
    }

    /// Changes the surfaces of an output.
    pub fn change<T>(&mut self, output: &str, change: impl FnOnce(&mut Vec<Surface>) -> T) -> T {
        let mut surfaces = self.outputs.remove(output).unwrap_or_default();
        let given = change(&mut surfaces);
        if !surfaces.is_empty() {
            self.outputs.insert(output.to_string(), surfaces);
        }
        given
    }

    /// Makes the sides of the surfaces soft at which two of these beams overlap in the picture, by as much as they do, and no
    /// other side.
    pub fn softens(&mut self, beams: &[String]) {
        let all: Vec<Vec<Surface>> = beams.iter().map(|of| self.surfaces(of).to_vec()).collect();
        for (k, beam) in beams.iter().enumerate() {
            let others = all.iter().enumerate().filter(|(j, _)| *j != k);
            let others: Vec<&Surface> = others.flat_map(|(_, of)| of).collect();
            self.change(beam, |of| {
                for surface in of {
                    let mut soft = [0.0f64; 4];
                    for other in &others {
                        let wide = surface.overlaps(other);
                        soft = [0, 1, 2, 3].map(|side| soft[side].max(wide[side]));
                    }
                    surface.is_soft(soft);
                }
            });
        }
    }

    /// Takes each output from `there` whose surfaces are still those of `kept` here: someone else has changed them.
    pub fn takes_over(&mut self, kept: &Mapping, there: &Mapping) {
        let outputs = kept.outputs.keys().chain(there.outputs.keys());
        for output in outputs {
            if self.surfaces(output) == kept.surfaces(output) {
                self.change(output, |of| *of = there.surfaces(output).to_vec());
            }
        }
    }

    /// The mapping as this text says it; none where it is not one that says one.
    pub fn read(text: &str) -> Option<Mapping> {
        let all = Json::read(text)?;
        let Json::Object(outputs) = all.get("outputs")? else {
            return None;
        };
        let outputs = outputs.iter().map(|(output, surfaces)| {
            let surfaces = surfaces.items()?.iter().map(Surface::read);
            Some((output.clone(), surfaces.collect::<Option<Vec<_>>>()?))
        });
        let outputs: BTreeMap<String, Vec<Surface>> = outputs.collect::<Option<_>>()?;
        let outputs = outputs.into_iter().filter(|(_, of)| !of.is_empty());
        Some(Mapping {
            outputs: outputs.collect(),
        })
    }

    /// The text that says it, a line for each surface.
    pub fn text(&self) -> String {
        let outputs = self.outputs.iter().map(|(output, surfaces)| {
            let lines = surfaces.iter().map(|of| format!("\n      {}", of.json()));
            let lines = lines.collect::<Vec<_>>().join(",");
            format!("\n    {}: [{lines}\n    ]", Json::from(output.as_str()))
        });
        let outputs = outputs.collect::<Vec<_>>().join(",");
        format!("{{\n  \"outputs\": {{{outputs}\n  }}\n}}\n")
    }
}
