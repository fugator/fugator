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
        let mut corners = Vec::new();
        if self.one_in(2) {
            let sides = [self.between(0.5, 4.0), self.between(0.5, 3.0)];
            corners = self.net(axes, sides);
        } else {
            for _ in 0..3 * (1 + self.below(9)) {
                corners.push((self.point(axes), self.color()));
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
        let has_colors = self.one_in(2);
        let mut strokes = String::from("[");
        for number in 0..1 + self.below(5) {
            let handles = 1 + 3 * (1 + self.below(3));
            let mut points: Vec<_> = (0..handles).map(|_| self.point(axes)).collect();
            if self.one_in(4) {
                // A straight one, or one without a length.
                let last = points[handles - 1].clone();
                points[1..].fill(last);
            }
            let points = points.iter().map(|of| match has_colors {
                true => {
                    let (width, color) = (self.between(0.5, 1.5), self.color());
                    format!("(P :pos {} :width {width:.6} :color {color})", vector(of))
                }
                false => vector(of),
            });
            let points: Vec<_> = points.collect();
            let width = match self.below(6) {
                0 => 0.0,
                1 => self.between(0.0, 0.01),
                2 => self.between(1.0, 5.0),
                _ => self.between(0.0, 0.6),
            };
            let id = if ids == 100 { number } else { self.below(ids) };
            let color = self.color();
            let points = points.join(" ");
            let of = if has_colors { "T" } else { "S" };
            let _ = write!(
                strokes,
                " ({of} :curve (curve [{points}]) :width {width:.6} :color {color} :id {id})"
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

    /// What draws, with its shapes, and often with a slot that gives the colour of a texel.
    fn shapes(&mut self, axes: usize) -> String {
        let is_a_mesh = self.one_in(2);
        let mut drawn = match is_a_mesh {
            true => format!("draw {}", self.mesh(axes)),
            false => format!("draw-strokes {}", self.strokes(axes)),
        };
        // What the slot reads: numbers between others, and those of a corner, an instance or an element.
        let mut numbers = vec!["outside", "f.color.r", "f.color.a"];
        if is_a_mesh {
            numbers.extend(["f.uv.x", "f.uv.y", "f.pos.x", "(float f.k)"]);
            if self.one_in(3) {
                drawn += " :instances [0.25 1.0 0.5]";
                numbers.push("i");
            }
        } else {
            numbers.extend(["f.u", "f.normal.x", "f.normal.y", "i.width", "(float i.id)"]);
        }
        if self.one_in(2) {
            let color = self.color_of_a_texel(&numbers, is_a_mesh);
            let _ = write!(drawn, " :fragment (fn [f i] {color})");
        }
        drawn
    }

    /// A colour from these numbers. Nothing in it jumps where one of them differs by a last digit.
    fn color_of_a_texel(&mut self, numbers: &[&str], is_a_mesh: bool) -> String {
        let is_that = match is_a_mesh {
            true => self.one_of(&["f.on", "(< f.k 2)"]),
            false => self.one_of(&["(= i.id 1)", "(< i.width 0.3)"]),
        };
        let [a, b, c, d] = [(); 4].map(|()| self.number(numbers, 2));
        match self.below(8) {
            0 => "f.color".to_string(),
            1 => "(rgba 1.0 0.5 0.25 0.5)".to_string(),
            2 => format!("(sample picture (vec2 {a} {b}))"),
            3 => format!("(* f.color {a})"),
            4 => format!("(if {is_that} f.color (rgba {a} {b} {c} 1.0))"),
            5 => {
                format!("(rgba (fold {a} (range 4) (fn [sum n] (+ sum (* 0.25 {b})))) {c} {d} 0.5)")
            }
            _ => format!("(rgba {a} {b} {c} (clamp {d} 0.0 1.0))"),
        }
    }

    fn number(&mut self, of: &[&str], depth: usize) -> String {
        if depth == 0 || self.one_in(3) {
            return match self.one_in(4) {
                true => format!("{:.6}", self.between(-1.0, 1.0)),
                false => self.one_of(of).to_string(),
            };
        }
        let [a, b] = [(); 2].map(|()| self.number(of, depth - 1));
        match self.below(6) {
            0 => format!("(+ {a} {b})"),
            1 => format!("(- {a} {b})"),
            2 => format!("(* {a} {b})"),
            3 => format!("(min {a} {b})"),
            4 => format!("(sin (* 2.0 {a}))"),
            _ => format!("(mix {a} {b} 0.25)"),
        }
    }

    /// A program that draws, and the size that it is for.
    pub fn scene(&mut self) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        let drawn = self.shapes(axes);
        let mut more = String::new();
        if self.one_in(2) {
            let _ = write!(more, " :camera {}", self.camera());
        }
        let has_depths = self.one_in(3);
        let onto = if has_depths {
            5 + self.below(2)
        } else {
            self.below(5)
        };
        let _ = match onto {
            0 => Ok(()),
            5 => write!(more, " :depth true"),
            // Two drawings whose depths meet.
            6 => {
                let other = format!("({}{more} :depth true)", self.shapes(axes));
                write!(more, " :depth true :into {other}")
            }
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
        let text = program(axes, &format!("({drawn}{more})"));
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
    let corners = corners.iter().enumerate();
    let corners = corners.map(|(n, (at, color))| {
        let (u, v) = ((7 * n % 5) as f64 / 4.0, (3 * n % 7) as f64 / 6.0);
        let (pos, uv) = (vector(at), vector(&[u, v]));
        let (k, is_on) = (n / 3 % 4, n / 3 % 3 == 0);
        format!("(V :pos {pos} :color {color} :uv {uv} :k {k} :on {is_on})")
    });
    format!("(mesh [{}])", corners.collect::<Vec<_>>().join(" "))
}

fn program(axes: usize, gives: &str) -> String {
    format!(
        "(defrecord V (pos Vec{axes}) (color Color) (uv Vec2) (k Int) (on Bool))\n\
         (defrecord P (pos Vec{axes}) (width Float) (color Color))\n\
         (defrecord S (curve (Curve Vec{axes})) (width Float) (color Color) (id Int))\n\
         (defrecord T (curve (Curve P)) (width Float) (color Color) (id Int))\n\
         (let [outside 0.75\n\
         picture (generate (rel 0.5) (fn [p] (rgba p.uv.x p.uv.y 0.5 1.0)))]\n\
         {gives})"
    )
}

fn vector(of: &[f64]) -> String {
    // A number is written without an exponent.
    let numbers: Vec<_> = of.iter().map(|x| format!("{x:.9}")).collect();
    format!("(vec{} {})", of.len(), numbers.join(" "))
}
