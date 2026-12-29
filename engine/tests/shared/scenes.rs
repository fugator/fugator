//! Random programs that draw triangles or strokes, each with its own colours, for the tests that let a device draw them.

use std::fmt::Write;

/// The same numbers in each run (xorshift64*).
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % end
    }

    fn one_in(&mut self, end: usize) -> bool {
        self.below(end) == 0
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.below(1 << 20) as f64 / f64::from(1 << 20)
    }

    /// A place on one axis of a drawing: often one where the middle of a texel or a probe lies, and seldom far outside.
    fn place(&mut self) -> f64 {
        match self.below(24) {
            0 => self.between(-40.0, 40.0),
            1 => self.between(-3000.0, 3000.0),
            2..8 => (self.between(-2.0, 2.0) * 8.0).round() / 8.0,
            _ => self.between(-1.8, 1.8),
        }
    }

    fn color(&mut self) -> String {
        let mut channel = || match self.below(6) {
            0 => 0.0,
            1 => 1.0,
            2 => self.between(0.0, 4.0),
            _ => self.between(0.0, 1.0),
        };
        let [r, g, b] = [channel(), channel(), channel()];
        let a = if self.one_in(2) {
            1.0
        } else {
            self.between(0.0, 1.0)
        };
        format!("(rgba {r:.6} {g:.6} {b:.6} {a:.6})")
    }

    fn point(&mut self, axes: usize) -> Vec<f64> {
        let mut point = vec![self.place(), self.place()];
        if axes == 3 {
            point.push(match self.below(8) {
                0 => self.between(-30.0, 9.0),
                1..4 => 0.0,
                _ => self.between(-1.5, 1.5),
            });
        }
        point
    }

    /// The corners of a net of this size, whose triangles have their edges in common.
    fn net(&mut self, axes: usize, [wide, high]: [f64; 2]) -> Vec<Corner> {
        let [across, down] = [1 + self.below(7), 1 + self.below(5)];
        let off = self.one_of(&[0.0, 0.05, 0.3]);
        let mut points = Vec::new();
        for y in 0..=down {
            for x in 0..=across {
                let place = |n: usize, of: usize, side: f64| (n as f64 / of as f64 - 0.5) * side;
                let mut point = vec![place(x, across, wide), place(y, down, high), 0.0];
                point.iter_mut().for_each(|x| *x += self.between(-off, off));
                point.truncate(axes);
                points.push((point, self.color()));
            }
        }
        self.triangles(&points, [across, down])
    }

    /// Two triangles for each cell between points in rows, one more of them in each row and column than there are cells.
    fn triangles(&mut self, points: &[Corner], [across, down]: [usize; 2]) -> Vec<Corner> {
        let mut corners = Vec::new();
        for y in 0..down {
            for x in 0..across {
                let at = |x: usize, y: usize| y * (across + 1) + x;
                let [a, b, c, d] = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
                let two =
                    self.one_of(&[[a, b, c, b, d, c], [a, b, d, d, a, c], [c, a, b, b, c, d]]);
                corners.extend(two.map(|n| points[n].clone()));
            }
        }
        corners
    }

    fn mesh(&mut self, axes: usize) -> String {
        if self.one_in(40) {
            return "(mesh (list V))".to_string();
        }
        let mut corners = Vec::new();
        if self.one_in(2) {
            let sides = [self.between(0.5, 4.0), self.between(0.5, 3.0)];
            corners = self.net(axes, sides);
        } else {
            for _ in 0..1 + self.below(9) {
                let [a, b, mut c] = [0; 3].map(|_| self.point(axes));
                if self.one_in(3) {
                    // A thin one: its third corner lies nearly on the line through the others.
                    let (s, off) = (self.between(-1.0, 2.0), self.one_of(&[1e-6, 1e-4, 1e-2]));
                    for (n, x) in c.iter_mut().enumerate() {
                        *x = a[n] + (b[n] - a[n]) * s + self.between(-off, off);
                    }
                }
                corners.extend([a, b, c].map(|at| (at, self.color())));
            }
            if self.one_in(6) {
                // One without an area.
                corners[2] = corners[self.below(2)].clone();
            }
        }
        mesh(&corners)
    }

    fn strokes(&mut self, axes: usize) -> String {
        let ids = self.one_of(&[1, 3, 100]);
        let mut strokes = String::from("[");
        for number in 0..1 + self.below(5) {
            let handles = 1 + 3 * (1 + self.below(3));
            let mut points: Vec<_> = (0..handles).map(|_| self.point(axes)).collect();
            if self.one_in(4) {
                // A straight one, or one without a length.
                let last = points[handles - 1].clone();
                points[1..].fill(last);
            }
            let points: Vec<_> = points.iter().map(|of| vector(of)).collect();
            let width = match self.below(8) {
                0 => 0.0,
                // As wide as without its sign.
                6 => self.between(-0.3, 0.0),
                1 => self.between(0.0, 0.01),
                2 => self.between(1.0, 5.0),
                _ => self.between(0.0, 0.6),
            };
            let id = if ids == 100 { number } else { self.below(ids) };
            let color = self.color();
            let points = points.join(" ");
            let _ = write!(
                strokes,
                " (S :curve (curve [{points}]) :width {width:.6} :color {color} :id {id})"
            );
        }
        strokes + "]"
    }

    /// Often one that looks at the middle, from the front or from anywhere, and seldom from among the shapes.
    fn camera(&mut self) -> String {
        let far = self.one_of(&[1.0, 3.0, 9.0, 100.0]);
        let eye: Vec<f64> = (0..3).map(|_| self.between(-far, far)).collect();
        let target: Vec<f64> = (0..3).map(|_| self.between(-0.5, 0.5)).collect();
        let up = self.one_of(&[
            "(vec3 0.0 1.0 0.0)",
            "(vec3 0.3 1.0 -0.2)",
            "(vec3 1.0 0.0 0.1)",
        ]);
        let fov = self.between(5.0, 120.0);
        let [near, far] = match self.below(3) {
            0 => [self.between(0.1, 2.0), self.between(2.0, 12.0)],
            _ => [0.01, 1000.0],
        };
        format!(
            "(camera :eye {} :target {} :up {up} :fov {fov:.6} :near {near:.6} :far {far:.6})",
            vector(&eye),
            vector(&target)
        )
    }

    /// A net that goes beyond the target to all sides, with one colour, so that a gap between two triangles or a probe that
    /// two of them cover shows. Its corners lie half between four probes, so many of its edges go through probes, but for
    /// the last digits of their places. With the size that it is for.
    pub fn closed_net(&mut self) -> (String, [u32; 2]) {
        let color = self.color();
        let sides = [20 + self.below(60), 20 + self.below(40)];
        // How many probes lie between one corner and the next one to each side.
        let cell = [0, 1].map(|_| self.one_of(&[8, 12, 20, 24, 36]));
        let cells = [0, 1].map(|n| (4 * sides[n]).div_ceil(cell[n]) + 2);
        // A corner stays near enough to its place that no triangle turns over.
        let farthest = if cell[0].min(cell[1]) < 20 { 1 } else { 3 };
        let off = self.one_of(&[0, 0, 1, farthest]);
        let mut points = Vec::new();
        for y in 0..=cells[1] {
            for x in 0..=cells[0] {
                let mut place = |n: usize, at: usize| {
                    let probe = (at * cell[n] + self.below(2 * off + 1)) as f64;
                    let probe = probe - (cell[n] + off) as f64;
                    (probe / 4.0 - sides[n] as f64 / 2.0) * 2.0 / sides[1] as f64
                };
                points.push((vec![place(0, x), -place(1, y)], color.clone()));
            }
        }
        let corners = self.triangles(&points, cells);
        let text = program(2, &format!("(draw {} :blend :add)", mesh(&corners)));
        (text, sides.map(|side| side as u32))
    }

    /// Triangles with an edge that is nearly level, goes through a row of probes and begins and ends far beyond the target. All
    /// have one colour, and each probe shows how many cover it. With the size that it is for.
    pub fn level(&mut self) -> (String, [u32; 2]) {
        const PROBES: f64 = 32.0;
        let mut corners = Vec::new();
        for _ in 0..200 {
            // The place of a probe from the top of the target down, and the last digits of a place there.
            let probe = (2 * self.below(32) + 1) as f64 / (2.0 * PROBES);
            let mut end = |x: f64| {
                let off = self.below(9) as f64 - 4.0;
                vec![x, 1.0 - 2.0 * probe + off / f64::from(1 << 24)]
            };
            let ends = [end(-5.0), end(5.0), vec![0.0, 9.0]];
            let color = "(rgba 0.015625 0.015625 0.015625 1.0)";
            corners.extend(ends.map(|at| (at, color.to_string())));
        }
        let text = program(2, &format!("(draw {} :blend :add)", mesh(&corners)));
        (text, [8, 8])
    }

    /// Lines across the whole target, some of them wider than it, in groups of one shape each, of which some parts let
    /// through what others cover. With the size that it is for.
    pub fn groups(&mut self) -> (String, [u32; 2]) {
        let mut lines = String::from("[");
        for _ in 0..2 + self.below(6) {
            let ends = [-9.0, 9.0].map(|x| vector(&[x, self.between(-1.2, 1.2)]));
            let [from, to] = &ends;
            let width = self.between(0.2, 1.5) * self.one_of(&[1.0, 5.0]);
            let (color, id) = (self.color(), self.below(3));
            let _ = write!(
                lines,
                " (S :curve (curve [{from} {from} {to} {to}]) :width {width:.6} :color {color} :id {id})"
            );
        }
        let text = program(2, &format!("(draw-strokes {lines}])"));
        let sides = [40 + self.below(80), 40 + self.below(80)];
        (text, sides.map(|side| side as u32))
    }

    /// A floor of triangles with one colour under a camera that sees nothing else, though some of them go on behind it. With
    /// the size that it is for.
    pub fn floor(&mut self) -> (String, [u32; 2]) {
        const CELLS: usize = 7;
        let color = self.color();
        let mut points = Vec::new();
        for z in 0..=CELLS {
            for x in 0..=CELLS {
                let place = [x, z].map(|n| 3.0 * (n as f64 - CELLS as f64 / 2.0));
                let [x, z] = place.map(|at| at + self.between(-0.7, 0.7));
                points.push((vec![x, 0.0, z], color.clone()));
            }
        }
        let corners = self.triangles(&points, [CELLS; 2]);
        let target = [self.between(-1.0, 1.0), 0.0, self.between(0.2, 1.0)];
        let camera = format!(
            "(camera :eye (vec3 0.0 1.0 0.0) :target {} :up (vec3 0.0 1.0 0.0) :fov {:.6} :near {:.6} :far 30.0)",
            vector(&target),
            self.between(5.0, 30.0),
            self.between(0.1, 0.8)
        );
        let drawn = format!("(draw {} :blend :add :camera {camera})", mesh(&corners));
        let sides = [20 + self.below(60), 20 + self.below(40)];
        (program(3, &drawn), sides.map(|side| side as u32))
    }

    /// A program that draws, and the size that it is for.
    pub fn scene(&mut self) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        let is_a_mesh = self.one_in(2);
        let shapes = if is_a_mesh {
            self.mesh(axes)
        } else {
            self.strokes(axes)
        };
        let by = if is_a_mesh { "draw" } else { "draw-strokes" };
        let mut more = String::new();
        if self.one_in(2) {
            let _ = write!(more, " :camera {}", self.camera());
        }
        let _ = match self.below(5) {
            0 => Ok(()),
            1 => write!(
                more,
                " :into (generate (rel 1.0) (fn [p] {}))",
                self.color()
            ),
            _ => write!(
                more,
                " :into (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y 0.5 {:.6})))",
                self.between(0.0, 1.0)
            ),
        };
        more += self.one_of(&[
            "",
            " :blend :over",
            " :blend :add",
            " :blend :max",
            " :blend :replace",
        ]);
        let text = program(axes, &format!("({by} {shapes}{more})"));
        let sides = match self.below(4) {
            0 => [1 + self.below(9), 1 + self.below(9)],
            _ => [1 + self.below(90), 1 + self.below(60)],
        };
        (text, sides.map(|side| side as u32))
    }
}

/// A place and a colour.
type Corner = (Vec<f64>, String);

fn mesh(corners: &[Corner]) -> String {
    let corners = corners.iter();
    let corners = corners.map(|(at, color)| format!("(V :pos {} :color {color})", vector(at)));
    format!("(mesh [{}])", corners.collect::<Vec<_>>().join(" "))
}

fn program(axes: usize, gives: &str) -> String {
    format!(
        "(defrecord V (pos Vec{axes}) (color Color))\n\
         (defrecord S (curve (Curve Vec{axes})) (width Float) (color Color) (id Int))\n\
         {gives}"
    )
}

fn vector(of: &[f64]) -> String {
    // A number is written without an exponent.
    let numbers: Vec<_> = of.iter().map(|x| format!("{x:.9}")).collect();
    format!("(vec{} {})", of.len(), numbers.join(" "))
}
