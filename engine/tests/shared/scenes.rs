//! Random programs that draw triangles, strokes or texts, each with its own colours or other values, for the tests that let a
//! device draw them.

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
        let has_colors = self.one_in(2);
        let count = 1 + self.below(5);
        self.so_many_strokes(axes, count, (ids, has_colors))
    }

    /// The numbers of these many are no more than so many, or each has its own if these are 100.
    fn so_many_strokes(
        &mut self,
        axes: usize,
        count: usize,
        (ids, has_colors): (usize, bool),
    ) -> String {
        let mut strokes = String::from("[");
        for number in 0..count {
            let handles = 1 + 3 * (1 + self.below(3));
            let mut points: Vec<_> = (0..handles).map(|_| self.point(axes)).collect();
            // A straight one, or one that stands in one place.
            if let still @ ..2 = self.below(6) {
                let last = points[handles - 1].clone();
                points[1 - still..].fill(last);
            }
            let points = points.iter().map(|of| match has_colors {
                true => {
                    let (width, color) = (self.between(0.5, 1.5), self.color());
                    format!("(P :pos {} :width {width:.6} :color {color})", vector(of))
                }
                false => vector(of),
            });
            let points: Vec<_> = points.collect();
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

    /// What draws, with its shapes, and where a slot may give the value of a texel, often with that: always, where that is no
    /// colour.
    fn shapes(&mut self, axes: usize, slot: Option<Gives>) -> String {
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
        if let Some(gives) = slot
            && (gives != Gives::Color || self.one_in(2))
        {
            let value = self.value_of_a_texel(gives, &numbers, is_a_mesh);
            let _ = write!(drawn, " :fragment (fn [f i] {value})");
        }
        drawn
    }

    fn value_of_a_texel(&mut self, gives: Gives, numbers: &[&str], is_a_mesh: bool) -> String {
        let (is_that, int) = match is_a_mesh {
            true => (self.one_of(&["f.on", "(< f.k 2)"]), "f.k"),
            false => (self.one_of(&["(= i.id 1)", "(< i.width 0.3)"]), "i.id"),
        };
        let mut number = || self.number(numbers, 1);
        match gives {
            Gives::Color => self.color_of_a_texel(numbers, is_that),
            Gives::Float => number(),
            Gives::Vector => format!("(vec3 {} {} {})", number(), number(), number()),
            Gives::Int => format!("(+ 1 {int})"),
            Gives::Bool => is_that.to_string(),
            Gives::Case => format!("(if {is_that} (Blau) (Rot))"),
            Gives::Numbers => {
                let (wide, way) = (number(), format!("(vec2 {} {})", number(), number()));
                let color = self.color_of_a_texel(numbers, is_that);
                format!("(N :wide {wide} :color {color} :way {way} :two {color})")
            }
            Gives::All => {
                let (wide, cell) = (number(), format!("(ivec2 {int} (- 3 {int}))"));
                let color = self.color_of_a_texel(numbers, is_that);
                format!(
                    "(A :nr {int} :on {is_that} :color {color} :cell {cell} :wide {wide} :tone (if {is_that} (Gelb) (Blau)))"
                )
            }
        }
    }

    /// What the target holds before in the texel `p`.
    fn value_before(&mut self, gives: Gives) -> String {
        let (int, is_on) = ("(int (* 9.0 p.uv.x))", "(< p.uv.y 0.5)");
        let color = match self.one_in(3) {
            true => self.color(),
            false => format!("(rgba p.uv.x p.uv.y 0.5 {:.6})", self.between(0.0, 1.0)),
        };
        let case = format!("(if {is_on} (Gelb) (Blau))");
        match gives {
            Gives::Color => color,
            Gives::Float => "(* 3.1 p.uv.x)".to_string(),
            Gives::Vector => "(vec3 p.uv.x (sin p.uv.y) 0.1)".to_string(),
            Gives::Int => int.to_string(),
            Gives::Bool => is_on.to_string(),
            Gives::Case => case,
            Gives::Numbers => format!("(N :wide p.uv.y :color {color} :way p.uv :two {color})"),
            Gives::All => format!(
                "(A :nr {int} :on {is_on} :color {color} :cell (ivec2 7 {int}) :wide p.uv.x :tone {case})"
            ),
        }
    }

    /// A colour from these numbers. Nothing in it jumps where one of them differs by a last digit.
    fn color_of_a_texel(&mut self, numbers: &[&str], is_that: &str) -> String {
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
        match self.below(7) {
            0 => format!("(+ {a} {b})"),
            1 => format!("(- {a} {b})"),
            2 => format!("(* {a} {b})"),
            3 => format!("(min {a} {b})"),
            4 => format!("(sin (* 2.0 {a}))"),
            5 => format!("(noise3 (vec3 {a} {b} 0.3))"),
            _ => format!("(mix {a} {b} 0.25)"),
        }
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

    /// Level strokes with an edge that goes through a row of probes, but for the last digits, and with ends far beyond the
    /// target. Each probe shows how many cover it. With the size that it is for.
    pub fn rims(&mut self) -> (String, [u32; 2]) {
        const PROBES: f64 = 32.0;
        let mut strokes = String::from("[");
        for id in 0..100 {
            let edge = 1.0 - (2 * self.below(32) + 1) as f64 / PROBES;
            let width = self.between(0.01, 0.4);
            let middle = edge + width * self.one_of(&[-0.5, 0.5]);
            let ends = [-9.0, 9.0].map(|x| {
                let off = self.below(9) as f64 - 4.0;
                vector(&[x, middle + off / f64::from(1 << 24)])
            });
            let [from, to] = &ends;
            let _ = write!(
                strokes,
                " (S :curve (curve [{from} {from} {to} {to}]) :width {width:.9} :color (rgba 0.015625 0.015625 0.015625 1.0) :id {id})"
            );
        }
        let text = program(2, &format!("(draw-strokes {strokes}] :blend :add)"));
        (text, [8, 8])
    }

    /// Strokes with depths in a scene that is as small as another power of two each time, down to a millionth and far below:
    /// there the products of their products have no longer all their digits. With the size that it is for.
    pub fn tiny(&mut self) -> (String, [u32; 2]) {
        let unit = 0.5f64.powi(4 + self.below(20) as i32);
        let number = |x: f64| format!("{:.40}", x * unit);
        let vector = |of: [f64; 3]| format!("(vec3 {})", of.map(number).join(" "));
        let mut strokes = String::from("[");
        for id in 0..1 + self.below(4) {
            let points = [(); 4].map(|()| {
                let at = [(-0.5, 0.5), (-0.5, 0.5), (-3.0, -1.0)].map(|(a, b)| self.between(a, b));
                let (width, color) = (number(self.between(0.05, 1.0)), self.color());
                format!("(P :pos {} :width {width} :color {color})", vector(at))
            });
            let points = points.join(" ");
            let _ = write!(
                strokes,
                " (T :curve (curve [{points}]) :width 1.0 :color (rgb 1.0 1.0 1.0) :id {id})"
            );
        }
        let [origin, ahead] = [0.0, -1.0].map(|z| vector([0.0, 0.0, z]));
        let [near, far] = [0.05, 100.0].map(number);
        let more = match self.one_in(2) {
            true => " :fragment (fn [f i] (rgb f.u f.normal.x f.normal.z))",
            false => "",
        };
        let text = format!(
            "(draw-strokes {strokes}] :depth true :camera (camera :eye {origin} :target {ahead} \
             :up (vec3 0.0 1.0 0.0) :fov 40.0 :near {near} :far {far}){more})"
        );
        (program(3, &text), [24, 16])
    }

    /// Triangles or strokes in the space onto all sorts of fields, with depths and always the same `:fragment`; often some of
    /// them cover the whole target, one behind the other. With the size that it is for.
    pub fn deep(&mut self) -> (String, [u32; 2]) {
        let is_a_mesh = self.one_in(2);
        let number = |x: f64| format!("{x:.6}");
        let mut shapes = String::from("[");
        let is_around_the_eye = !is_a_mesh && self.one_in(4);
        if is_around_the_eye {
            // It stands in one place, and so near the eye of the view without a camera that this lies in the last of its balls, but
            // often in none before that.
            let wide = self.between(0.1, 2.0);
            let way = [(); 3].map(|()| self.between(-1.0, 1.0));
            let long = way.iter().map(|x| x * x).sum::<f64>().sqrt().max(0.01);
            let far = 0.5 * wide * self.between(0.8, 1.02) / long;
            let at = vector(&[way[0] * far, way[1] * far, 8.0 + way[2] * far]);
            let widths = [0.1, 0.1, 0.1, wide].map(|x| format!("{x:.6}"));
            let points =
                widths.map(|x| format!("(P :pos {at} :width {x} :color {})", self.color()));
            let points = points.join(" ");
            let _ = write!(
                shapes,
                " (T :curve (curve [{points}]) :width 1.0 :color (rgb 1.0 1.0 1.0) :id 0)"
            );
        }
        for id in 1..2 + self.below(6) {
            // One that stands across the view, leans to it or goes along it.
            let deep = self.between(-3.0, 1.0);
            let lean = self.one_of(&[0.0, 0.3, 3.0]);
            let wide = self.one_of(&[0.1, 1.0, 9.0]);
            let at = [0; 2].map(|_| self.between(-1.0, 1.0));
            let point = |dice: &mut Dice, x: f64, y: f64| {
                let z = deep + dice.between(-lean, lean);
                vector(&[at[0] + wide * x, at[1] + wide * y, z])
            };
            if is_a_mesh {
                for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)] {
                    let pos = point(self, x, y);
                    let (color, k) = (self.color(), self.below(4));
                    let (u, on) = (number(self.between(0.0, 1.0)), self.one_in(2));
                    let _ = write!(
                        shapes,
                        " (V :pos {pos} :color {color} :uv (vec2 {u} 0.5) :k {k} :on {on})"
                    );
                }
            } else {
                let along = self.one_of(&[0.0, 0.01, 1.0]);
                let [from, to] = [-1.0, 1.0].map(|x| point(self, x * along, 0.1 * x * along));
                let width = number(wide * self.between(0.0, 1.5));
                let points = [&from, &from, &to, &to].map(|pos| {
                    let (thin, color) = (number(self.between(0.2, 1.0)), self.color());
                    format!("(P :pos {pos} :width {thin} :color {color})")
                });
                let points = points.join(" ");
                let _ = write!(
                    shapes,
                    " (T :curve (curve [{points}]) :width {width} :color (rgb 1.0 1.0 1.0) :id {id})"
                );
            }
        }
        let (drawn, value) = match is_a_mesh {
            true => (
                format!("draw (mesh {shapes}])"),
                "(A :nr f.k :on f.on :color f.color :cell (ivec2 f.k 1) :wide f.uv.x :tone (if f.on (Gelb) (Blau)))",
            ),
            false => (
                format!("draw-strokes {shapes}]"),
                "(A :nr i.id :on (= i.id 1) :color f.color :cell (ivec2 i.id 1) :wide f.u :tone (Rot))",
            ),
        };
        let more = match !is_around_the_eye && self.one_in(2) {
            true => format!(" :camera {}", self.camera()),
            false => String::new(),
        };
        let text =
            format!("({drawn} :fragment (fn [f i] {value}) :blend :replace :depth true{more})");
        let sides = [0; 2].map(|_| 20 + self.below(60) as u32);
        (program(3, &text), sides)
    }

    /// A program that draws shapes with their own colours, and the size that it is for.
    pub fn colors(&mut self) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        self.drawn(axes, None, Dice::shapes)
    }

    /// Strokes for several ticks, of which few are others in each than in the last one: onto nothing, or onto a picture that
    /// stands; or, if it `is_anew`, onto another picture with the same texels in each tick. With the size that it is for.
    pub fn moving(&mut self, is_anew: bool) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        let (count, has_colors) = (4 + self.below(9), self.one_in(2));
        let ids = self.one_of(&[100, 100, 4]);
        let strokes = self.so_many_strokes(axes, count, (ids, has_colors));
        let (one, other) = (self.below(count), 1 + self.below(count));
        let of_two = |then: &str, or: &str| {
            format!("(fn [s] (if (or (= s.id {one}) (= s.id (mod n {other}))) {then} {or}))")
        };
        let moves = match self.below(6) {
            0 => format!(" :grow {}", of_two("(* 0.15 (float n))", "1.0")),
            1 => format!(" :width {}", of_two("(* 0.05 (float n))", "s.width")),
            2 => format!(
                " :color {}",
                of_two("(rgba 0.2 0.9 (* 0.1 (float n)) 0.5)", "s.color")
            ),
            // Only in a plane a curve has a side to go to.
            3 if axes == 2 => {
                format!(" :offset (fn [s p u] (if (= s.id {one}) (* 0.03 (float n)) 0.0))")
            }
            3 | 4 => format!(
                " :order {}",
                of_two("(+ 0.5 (float s.id))", "(float (- 0 s.id))")
            ),
            _ => String::new(),
        };
        // Without a slot the last one comes and goes.
        let strokes = match moves.is_empty() {
            true => format!("(take {strokes} (- {count} (mod n 2)))"),
            false => strokes,
        };
        let blend = self.one_of(&["", " :blend :add", " :blend :max", " :blend :replace"]);
        let mut more = moves + blend;
        if self.one_in(3) {
            let _ = write!(more, " :camera {}", self.camera());
        }
        let zero = if is_anew { "(* 0.0 (float n))" } else { "0.0" };
        let has_ground = self.one_in(2);
        // Where there is none, it is what has no colour and lets all through.
        let ground = match has_ground {
            true => format!("p.uv.x p.uv.y {zero} 0.75"),
            false => format!("0.0 0.0 0.0 {zero}"),
        };
        if has_ground || is_anew {
            let _ = write!(more, " :into (generate (rel 1.0) (fn [p] (rgba {ground})))");
        }
        let text = format!("(let [n (+ (prev n 0) 1)] (draw-strokes {strokes}{more}))");
        let sides = match self.below(3) {
            0 => [1 + self.below(300), 1 + self.below(12)],
            _ => [1 + self.below(70), 1 + self.below(40)],
        };
        (program(axes, &text), sides.map(|side| side as u32))
    }

    /// One that draws also with `:fragment`, and onto other fields than colours.
    pub fn scene(&mut self) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        let gives = match self.below(2) {
            0 => Gives::Color,
            _ => self.one_of(&[
                Gives::Float,
                Gives::Vector,
                Gives::Int,
                Gives::Bool,
                Gives::Case,
                Gives::Numbers,
                Gives::Numbers,
                Gives::All,
                Gives::All,
                Gives::All,
            ]),
        };
        self.drawn(axes, Some(gives), Dice::shapes)
    }

    /// A mesh once for each texel of a raster, which `:vertex` puts there, small or large and seldom at a place that is no
    /// finite number; often also with `:fragment`.
    pub fn crowd(&mut self) -> (String, [u32; 2]) {
        let axes = 2 + self.below(2);
        let slot = self.one_of(&[
            None,
            Some(Gives::Color),
            Some(Gives::Color),
            Some(Gives::Numbers),
            Some(Gives::All),
        ]);
        self.drawn(axes, slot, Dice::mesh_of_a_crowd)
    }

    fn mesh_of_a_crowd(&mut self, axes: usize, slot: Option<Gives>) -> String {
        let mesh = self.mesh(axes);
        let side = self.one_of(&["0.02", "0.08", "0.2"]);
        let wide = self.one_of(&[1.0, 2.5, 2.5, 9.0]);
        let deep = self.one_of(&[0.0, 1.0, 12.0]);
        let z = format!(" (* {deep:.1} (- (* p.uv.x p.uv.y) 0.5))");
        let z = if axes == 3 { z } else { String::new() };
        let at =
            format!("(vec{axes} (* {wide:.1} (- p.uv.x 0.5)) (* {wide:.1} (- p.uv.y 0.5)){z})");
        let size = self.one_of(&[0.03, 0.1, 0.3, 1.0]);
        let mut numbers = vec!["outside", "f.color.r", "f.color.a", "f.uv.x", "f.pos.y"];
        let (texel, vertex) = if self.one_in(3) {
            numbers.extend(["i.x", "i.y"]);
            let vertex = format!("(with v :pos (+ i (* {size} v.pos)))");
            (at, vertex)
        } else {
            numbers.extend(["i.size", "i.at.x", "(float i.k)"]);
            let color = self.color();
            // Sometimes that of every fifth one is infinite.
            let size = match self.one_in(5) {
                true => format!("(/ {size} (float (mod p.px.x 5)))"),
                false => format!("(* {size} p.uv.y)"),
            };
            let tone = "(if (< p.uv.y 0.4) (Rot) (Blau))";
            let texel = format!(
                "(I :at {at} :size {size} :color {color} :k p.px.x :on (< p.uv.x 0.7) :tone {tone})"
            );
            let vertex = self.one_of(&[
                "(with v :pos (+ i.at (* i.size v.pos)))",
                "(with v :pos (+ i.at (* i.size v.pos)) :color i.color :k (+ v.k i.k))",
                "(if i.on (with v :pos (+ i.at (* i.size v.pos)) :on (= i.k v.k)) (with v :pos i.at))",
                "(with v :pos (+ i.at (* (* i.size (float (mod (+ v.k i.k) 3))) v.pos)))",
                "(match i.tone ((Rot) (with v :pos (+ i.at (* 0.1 v.pos)))) ((Gelb) v) ((Blau) (with v :pos (+ i.at (* i.size v.pos)))))",
            ]);
            (texel, vertex.to_string())
        };
        let mut drawn = format!(
            "draw {mesh} :instances (generate (rel {side}) (fn [p] {texel})) :vertex (fn [v i] {vertex})"
        );
        if let Some(gives) = slot {
            let value = self.value_of_a_texel(gives, &numbers, true);
            let _ = write!(drawn, " :fragment (fn [f i] {value})");
        }
        drawn
    }

    fn drawn(
        &mut self,
        axes: usize,
        slot: Option<Gives>,
        shapes: fn(&mut Dice, usize, Option<Gives>) -> String,
    ) -> (String, [u32; 2]) {
        let drawn = shapes(self, axes, slot);
        let gives = slot.unwrap_or(Gives::Color);
        let mut more = String::new();
        if self.one_in(2) {
            let _ = write!(more, " :camera {}", self.camera());
        }
        // What does not mix can only take the place of what was there (DRAW-98).
        let is_mixing = matches!(
            gives,
            Gives::Color | Gives::Float | Gives::Vector | Gives::Numbers
        );
        let blend = match is_mixing {
            true => self.one_of(&[
                "",
                " :blend :over",
                " :blend :add",
                " :blend :max",
                " :blend :replace",
            ]),
            false => " :blend :replace",
        };
        more += blend;
        // Beside depths a value is a colour or a record (DRAW-48).
        let has_depths = matches!(gives, Gives::Color | Gives::Numbers | Gives::All);
        let has_depths = has_depths && self.one_in(3);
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
                let other = format!("({}{more} :depth true)", shapes(self, axes, slot));
                write!(more, " :depth true :into {other}")
            }
            _ => write!(
                more,
                " :into (generate (rel 1.0) (fn [p] {}))",
                self.value_before(gives)
            ),
        };
        let text = program(axes, &format!("({drawn}{more})"));
        let sides = match self.below(4) {
            0 => [1 + self.below(9), 1 + self.below(9)],
            _ => [1 + self.below(90), 1 + self.below(60)],
        };
        (text, sides.map(|side| side as u32))
    }
}

impl Dice {
    /// One text or several, seen from anywhere, onto nothing or onto another picture, and sometimes over that a line of a
    /// `hud`.
    /// With the size that it is for.
    pub fn texts(&mut self) -> (String, [u32; 2]) {
        let is_alone = self.one_in(3);
        let mut text = match is_alone {
            true => {
                let (layout, at) = (self.layout(), self.at_a_place());
                let opacity = self.one_of(&["0.0", "0.4", "1.0"]);
                let (pose, color) = (self.pose(), self.color());
                format!("text {layout} :at {at} :pose {pose} :color {color} :opacity {opacity}")
            }
            false => {
                let signs = (0..1 + self.below(9)).map(|_| {
                    let (layout, at) = (self.layout(), self.at_a_place());
                    let (pose, color) = (self.pose(), self.color());
                    format!("(Schild :text (layout {layout}) :at {at} :pose {pose} :color {color})")
                });
                format!("draw-text [{}]", signs.collect::<Vec<_>>().join(" "))
            }
        };
        if self.one_in(2) {
            let _ = write!(text, " :camera {}", self.camera());
        }
        text += self.one_of(&["", " :blend :add", " :blend :max", " :blend :replace"]);
        let before = "(generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y 0.5 0.75)))";
        // A `text` has no depths.
        text = match self.below(if is_alone { 3 } else { 5 }) {
            0 | 1 => format!("({text})"),
            2 => format!("({text} :into {before})"),
            3 => format!("(let [b ({text} :depth true)] b.color)"),
            // A net goes through the texts.
            _ => {
                let net = self.net(3, [3.0, 2.0]);
                let net = format!("(draw {} :depth true)", mesh(&net));
                format!("(let [b ({text} :depth true :into {net})] b.color)")
            }
        };
        if self.one_in(3) {
            text = format!("(hud {text} \"fps 60\\nms 16\")");
        }
        let sides = [1 + self.below(120), 1 + self.below(80)].map(|side| side as u32);
        let schild = "(defrecord Schild (text Layout) (at Vec3) (pose Pose) (color Color))";
        (format!("{schild}\n{}", program(3, &text)), sides)
    }

    /// The signs of a text and how it is set.
    fn layout(&mut self) -> String {
        let of = self.one_of(&[
            "a",
            "ab c",
            "wo ist es\\nhier",
            "",
            " ",
            "lange Zeile mit Text",
        ]);
        let size = match self.below(6) {
            0 => self.between(0.001, 0.05),
            1 => self.between(2.0, 30.0),
            _ => self.between(0.05, 1.5),
        };
        let align = self.one_of(&[":left", ":center", ":right"]);
        format!("\"{of}\" :size {size:.6} :align {align}")
    }

    fn at_a_place(&mut self) -> String {
        let point = self.point(3);
        vector(&point)
    }

    /// Often one that changes nothing, and otherwise one that turns what lies in it, too.
    fn pose(&mut self) -> String {
        if self.one_in(2) {
            return "(pose)".to_string();
        }
        let axis: Vec<f64> = (0..3).map(|_| self.between(0.1, 1.0)).collect();
        let (angle, scale) = (self.between(-3.0, 3.0), self.between(0.2, 2.0));
        let (pos, axis) = (self.at_a_place(), vector(&axis));
        format!("(pose :pos {pos} :rot (turn {axis} {angle:.6}) :scale {scale:.6})")
    }
}

/// What a drawing gives in a texel.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gives {
    Color,
    Float,
    Vector,
    Int,
    Bool,
    Case,
    /// A record of numbers that mix, with two colours.
    Numbers,
    /// One in which most of the fields do not mix.
    All,
}

/// A place and a colour.
type Corner = (Vec<f64>, String);

fn mesh(corners: &[Corner]) -> String {
    let corners = corners.iter().enumerate();
    let corners = corners.map(|(n, (at, color))| {
        let (u, v) = ((7 * n % 5) as f64 / 4.0, (3 * n % 7) as f64 / 6.0);
        let (pos, uv) = (vector(at), vector(&[u, v]));
        // Each corner of a triangle has its own.
        let of_the_corner = n / 3 + n % 3;
        let (k, is_on) = (of_the_corner % 4, of_the_corner % 3 == 0);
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
         (defenum Tone (Rot) (Gelb) (Blau))\n\
         (defrecord I (at Vec{axes}) (size Float) (color Color) (k Int) (on Bool) (tone Tone))\n\
         (defrecord N (wide Float) (color Color) (way Vec2) (two Color))\n\
         (defrecord A (nr Int) (on Bool) (color Color) (cell IVec2) (wide Float) (tone Tone))\n\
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
