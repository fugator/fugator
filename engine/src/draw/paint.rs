//! Painting (DRAW-40, DRAW-43): which probes of a target each shape covers, one shape after the other,
//! and how its values mix into them. A target is painted in bands of rows, so that the seventeen
//! probes of a texel are held only for a few texels at once.

use std::ops::Range;

use super::edge::Polygon;
use super::letters::{Letters, Seen};
use super::stroke::Stroke;
use super::triangle::{Plane, Triangle};
use super::tube::Tube;
use super::vector::V3;
use super::view::{MIDDLE, PROBES, Rays, View};

/// What it takes, in steps of the engine, to see whether a probe lies inside the edges of a triangle, and whether a
/// ray meets a tube.
const STEPS_OF_AN_EDGE: usize = 4;
const STEPS_OF_A_TUBE: usize = 8;

/// One shape: each probe that a part of it covers mixes once, with the value of the last part that
/// covers it.
#[derive(Clone, Debug)]
pub(crate) enum Shape {
    Triangle(Triangle),
    /// The strokes with the same id (DRAW-58).
    Strokes(Vec<Stroke>),
    /// A text: a probe that several of its signs cover mixes once, too (LETTER-38).
    Letters(Letters),
}

impl Shape {
    /// How much work it is to compute what a slot gets for a hit of this part, in steps of the engine.
    pub(crate) fn work_of_a_hit(&self, part: u32) -> usize {
        match self {
            Shape::Triangle(_) | Shape::Letters(_) => 1,
            Shape::Strokes(strokes) => STEPS_OF_A_TUBE * strokes[part as usize].tubes.len(),
        }
    }
}

/// The probes of a texel into which a part of a shape mixes its value there: a bit for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    /// The place of the texel in its band, row by row.
    pub(crate) texel: u32,
    pub(crate) shape: u32,
    pub(crate) part: u32,
    pub(crate) probes: u32,
}

/// The sixteen probes that fields with many use, and the middle for those with one (DRAW-42, DRAW-44).
pub(crate) const MANY: u32 = (1 << MIDDLE) - 1;
pub(crate) const ONE: u32 = 1 << MIDDLE;

/// A few rows of a target, while the shapes cover them one after the other.
pub(crate) struct Band {
    /// How many columns the target has.
    pub(crate) width: usize,
    pub(crate) rows: Range<usize>,
    /// The probes that some field or the depth uses, a bit for each.
    pub(crate) wanted: u32,
    /// The depth of each probe of each texel so far, where the target has depths (DRAW-47).
    pub(crate) depths: Option<Vec<[f32; PROBES]>>,
    /// What the shapes so far mix in, in their order.
    pub(crate) hits: Vec<Hit>,
}

impl Band {
    /// Covers the probes of the band by the next shape.
    pub(crate) fn cover(&mut self, rays: &Rays, index: u32, shape: &Shape) {
        match shape {
            Shape::Triangle(triangle) => {
                let [columns, rows] = triangle.seen.reach(rays);
                for row in shared(&rows, &self.rows) {
                    for column in columns.clone() {
                        let texel = [column, row];
                        let probes = covered(&triangle.seen, rays, texel, self.wanted);
                        self.hit(rays, index, &triangle.plane, texel, probes);
                    }
                }
            }
            Shape::Strokes(strokes) => self.cover_by_strokes(rays, index, strokes),
            Shape::Letters(letters) => self.cover_by_letters(rays, index, letters),
        }
    }

    /// These probes of a texel lie on a shape in this plane: those before which nothing else lies mix.
    fn hit(&mut self, rays: &Rays, shape: u32, plane: &Plane, texel: [usize; 2], mut probes: u32) {
        if self.depths.is_some() {
            for probe in each(probes) {
                let ray = rays.ray(texel, probe as usize);
                if !self.nearer(texel, probe, plane.depth(&rays.view, ray)) {
                    probes &= !(1 << probe);
                }
            }
        }
        if probes != 0 {
            self.hits.push(Hit {
                texel: self.place(texel) as u32,
                shape,
                part: 0,
                probes,
            });
        }
    }

    fn cover_by_letters(&mut self, rays: &Rays, shape: u32, letters: &Letters) {
        let [across, down] = self.reached(rays, letters);
        let mut there = vec![0; across.len() * down.len()];
        for seen in &letters.seen {
            let seen = match seen {
                Seen::Box(seen) => seen,
                Seen::Picture(seen) => {
                    seen.cover(rays, [&across, &down], self.wanted, &mut there);
                    continue;
                }
            };
            let [columns, rows] = seen.reach(rays);
            for row in shared(&rows, &down) {
                for column in columns.clone() {
                    let place = (row - down.start) * across.len() + column - across.start;
                    let probes = &mut there[place];
                    *probes |= covered(seen, rays, [column, row], self.wanted & !*probes);
                }
            }
        }
        for (place, probes) in there.into_iter().enumerate().filter(|(_, of)| *of != 0) {
            let texel = [
                across.start + place % across.len(),
                down.start + place / across.len(),
            ];
            self.hit(rays, shape, &letters.plane, texel, probes);
        }
    }

    /// The columns and the rows of the band in which all signs of a text lie.
    fn reached(&self, rays: &Rays, letters: &Letters) -> [Range<usize>; 2] {
        let here = letters.seen.iter().map(|seen| {
            let [columns, rows] = seen.reach(rays);
            [columns, shared(&rows, &self.rows)]
        });
        let here = here.filter(|sides| sides.iter().all(|side| !side.is_empty()));
        let both = |a: Range<usize>, b: Range<usize>| a.start.min(b.start)..a.end.max(b.end);
        let all = here.reduce(|[a, b], [c, d]| [both(a, c), both(b, d)]);
        all.unwrap_or([0..0, 0..0])
    }

    fn cover_by_strokes(&mut self, rays: &Rays, shape: u32, strokes: &[Stroke]) {
        let mut found: Vec<(u32, u32)> = Vec::new();
        for row in self.rows.clone() {
            let parts = strokes.iter().zip(0u32..);
            let tubes =
                parts.flat_map(|(stroke, part)| stroke.tubes.iter().map(move |tube| (part, tube)));
            let is_here = |tube: &Tube| tube.rows.contains(&row) && !tube.columns.is_empty();
            let in_row: Vec<(u32, &Tube)> = tubes.filter(|(_, tube)| is_here(tube)).collect();
            let mut next: Vec<usize> = (0..in_row.len()).collect();
            next.sort_by_key(|&tube| in_row[tube].1.columns.start);
            let mut next = next.into_iter().peekable();
            // The tubes that a ray through this column can meet, in their order.
            let mut here: Vec<usize> = Vec::new();
            let mut column = 0;
            loop {
                here.retain(|&tube| column < in_row[tube].1.columns.end);
                if here.is_empty() {
                    let Some(&tube) = next.peek() else { break };
                    column = column.max(in_row[tube].1.columns.start);
                }
                while let Some(tube) = next.next_if(|&tube| in_row[tube].1.columns.start <= column)
                {
                    here.insert(here.partition_point(|&other| other < tube), tube);
                }
                let texel = [column, row];
                found.clear();
                for probe in each(self.wanted) {
                    let ray = rays.ray(texel, probe as usize);
                    let there = here.iter().map(|&tube| in_row[tube]);
                    let there = there.filter(|(_, tube)| column < tube.columns.end);
                    let Some(last) = self.last_of(there, &rays.view, ray, (texel, probe)) else {
                        continue;
                    };
                    match found.iter_mut().find(|(part, _)| *part == last) {
                        Some((_, probes)) => *probes |= 1 << probe,
                        None => found.push((last, 1 << probe)),
                    }
                }
                let texel = self.place(texel) as u32;
                self.hits.extend(found.iter().map(|&(part, probes)| Hit {
                    texel,
                    shape,
                    part,
                    probes,
                }));
                column += 1;
            }
        }
    }

    /// The last part of a shape whose tubes the ray through a probe meets, unless the shape lies behind what is
    /// there.
    fn last_of<'t>(
        &mut self,
        tubes: impl Iterator<Item = (u32, &'t Tube)>,
        view: &View,
        ray: V3,
        (texel, probe): ([usize; 2], u32),
    ) -> Option<u32> {
        let (mut last, mut least) = (None, f32::INFINITY);
        for (part, tube) in tubes {
            if self.depths.is_some() {
                if let Some(depth) = tube.depth(view, ray) {
                    (last, least) = (Some(part), if depth < least { depth } else { least });
                }
            } else if last != Some(part) && tube.meets(view, ray) {
                last = Some(part);
            }
        }
        last.filter(|_| self.nearer(texel, probe, least))
    }

    /// How much work it is to cover the band by a shape, in steps of the engine: at most as many as the texels
    /// that it can reach ask for.
    pub(crate) fn work(&self, rays: &Rays, shape: &Shape) -> usize {
        let probes = self.wanted.count_ones() as usize;
        let of_a_polygon = |seen: &Polygon| {
            let [columns, rows] = seen.reach(rays);
            let (columns, rows) = (columns.len(), shared(&rows, &self.rows).len());
            let each_probe = if self.depths.is_some() {
                columns * rows
            } else {
                2 * (columns + rows)
            };
            1 + 2 * columns * rows + STEPS_OF_AN_EDGE * probes * each_probe
        };
        match shape {
            Shape::Triangle(triangle) => of_a_polygon(&triangle.seen),
            Shape::Letters(letters) => {
                let [across, down] = self.reached(rays, letters);
                let texels = 1 + across.len() * down.len();
                let work = letters.seen.iter().map(|seen| match seen {
                    Seen::Box(seen) => of_a_polygon(seen),
                    Seen::Picture(seen) => {
                        let [columns, rows] = seen.reach(rays);
                        let rows = shared(&rows, &self.rows).len();
                        1 + 2 * columns.len() * rows + STEPS_OF_AN_EDGE * seen.passes(rays, rows)
                    }
                });
                work.fold(texels, usize::saturating_add)
            }
            Shape::Strokes(strokes) => {
                let tubes = strokes.iter().flat_map(|stroke| &stroke.tubes);
                let work = tubes.map(|tube| {
                    let rows = shared(&tube.rows, &self.rows).len();
                    self.rows.len() + STEPS_OF_A_TUBE * probes * rows * tube.columns.len()
                });
                work.fold(1, usize::saturating_add)
            }
        }
    }

    /// The place of a texel in the band, row by row.
    fn place(&self, [column, row]: [usize; 2]) -> usize {
        (row - self.rows.start) * self.width + column
    }

    /// The column and the row in the target of the texel of a hit.
    pub(crate) fn texel(&self, hit: &Hit) -> [usize; 2] {
        let place = hit.texel as usize;
        [place % self.width, self.rows.start + place / self.width]
    }

    /// Whether a shape at this depth lies before the probe, which then takes its depth (DRAW-47).
    fn nearer(&mut self, texel: [usize; 2], probe: u32, depth: f32) -> bool {
        let place = self.place(texel);
        let Some(depths) = &mut self.depths else {
            return true;
        };
        let of = &mut depths[place][probe as usize];
        let nearer = depth < *of;
        if nearer {
            *of = depth;
        }
        nearer
    }
}

/// Which of these probes of a texel lie on what is seen of a shape.
fn covered(seen: &Polygon, rays: &Rays, texel: [usize; 2], probes: u32) -> u32 {
    match seen.covers_all(rays.texel(texel)) {
        Some(true) => probes,
        Some(false) => 0,
        None => each(probes)
            .filter(|&probe| seen.covers(rays.place(texel, probe as usize)))
            .fold(0, |all, probe| all | 1 << probe),
    }
}

/// The places of the bits that are set, the lowest first.
fn each(mut bits: u32) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        let next = (bits != 0).then(|| bits.trailing_zeros());
        bits &= bits.wrapping_sub(1);
        next
    })
}

/// What two ranges have in common.
pub(super) fn shared(a: &Range<usize>, b: &Range<usize>) -> Range<usize> {
    a.start.max(b.start)..a.end.min(b.end)
}

/// How the value of a shape mixes into a probe (DRAW-43, DRAW-96).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blend {
    Over,
    Add,
    Max,
    Replace,
}

impl Blend {
    /// The way that a keyword names, as it is written.
    pub(crate) fn of(name: &str) -> Option<Blend> {
        Some(match name {
            ":over" => Blend::Over,
            ":add" => Blend::Add,
            ":max" => Blend::Max,
            ":replace" => Blend::Replace,
            _ => return None,
        })
    }

    /// Mixes a value into some probes of a texel, channel by channel. `:over` lets through what the
    /// opacity of a colour leaves, and replaces a value of any other type, for which it is None.
    pub(crate) fn mix(
        self,
        probes: u32,
        onto: &mut [[f32; MIDDLE]],
        value: &[f32],
        opacity: Option<f32>,
    ) {
        let through = opacity.map(|opacity| 1.0 - opacity);
        for (onto, &value) in onto.iter_mut().zip(value) {
            for probe in each(probes & MANY) {
                let onto = &mut onto[probe as usize];
                *onto = match (self, through) {
                    (Blend::Over, Some(through)) => value + *onto * through,
                    (Blend::Over, None) | (Blend::Replace, _) => value,
                    (Blend::Add, _) => *onto + value,
                    // As `max` does (FINITE-23).
                    (Blend::Max, _) if value < *onto || value.is_nan() => *onto,
                    (Blend::Max, _) => value,
                };
            }
        }
    }
}

/// The mean of the sixteen probes of a texel (DRAW-42).
pub(crate) fn mean(probes: &[f32; MIDDLE]) -> f32 {
    let [first, rest @ ..] = probes;
    rest.iter().fold(*first, |sum, &probe| sum + probe) * 0.0625
}

/// The least of the sixteen depths of a texel (DRAW-49).
pub(crate) fn least(depths: &[f32; PROBES]) -> f32 {
    let [first, rest @ ..] = depths;
    rest[..MIDDLE - 1].iter().fold(
        *first,
        |least, &depth| if depth < least { depth } else { least },
    )
}

#[cfg(test)]
mod tests {
    use super::super::curve::Point;
    use super::super::edge::Polygon;
    use super::super::letters::{Letters, Seen};
    use super::super::outline::Region;
    use super::super::view::Camera;
    use super::*;

    const SIDES: [usize; 2] = [13, 9];

    /// Numbers that look like chance, the same in every run.
    struct Chance(u64);

    impl Chance {
        fn within(&mut self, low: f32, high: f32) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            low + (high - low) * ((self.0 >> 40) as f32 / (1u32 << 24) as f32)
        }

        fn place(&mut self, side: f32) -> V3 {
            [(); 3].map(|()| self.within(-side, side))
        }

        fn rays(&mut self) -> Rays {
            let camera = Camera {
                eye: self.place(4.0),
                target: self.place(1.0),
                up: [0.0, 1.0, 0.0],
                fov: self.within(20.0, 100.0),
                near: 1.0,
                far: self.within(3.0, 9.0),
            };
            let view = View::of(&camera).unwrap_or(View::CANVAS);
            Rays::new(view, SIDES[0], SIDES[1])
        }

        fn stroke(&mut self, rays: &Rays) -> Stroke {
            let point = |chance: &mut Chance| Point {
                place: chance.place(3.0),
                width: chance.within(-0.1, 1.0),
                color: [1.0; 4],
                length: 0.0,
            };
            let points = (0..4).map(|_| point(self)).collect();
            Stroke::new(points, 0.0, rays)
        }
    }

    fn band(rows: Range<usize>, depths: Option<f32>) -> Band {
        Band {
            width: SIDES[0],
            depths: depths.map(|far| vec![[far; PROBES]; SIDES[0] * rows.len()]),
            rows,
            wanted: MANY | ONE,
            hits: Vec::new(),
        }
    }

    /// The part that each probe of the target shows, and its depth.
    type Shown = Vec<(Option<u32>, Option<f32>)>;

    /// What a target shows that shapes have covered in bands of so many rows.
    fn shown(rays: &Rays, shapes: &[Shape], rows: usize, far: Option<f32>) -> Shown {
        let mut out = Vec::new();
        for start in (0..SIDES[1]).step_by(rows) {
            let mut band = band(start..(start + rows).min(SIDES[1]), far);
            for (shape, index) in shapes.iter().zip(0..) {
                band.cover(rays, index, shape);
            }
            let mut parts = vec![None; PROBES * SIDES[0] * band.rows.len()];
            for hit in &band.hits {
                for probe in each(hit.probes) {
                    parts[PROBES * hit.texel as usize + probe as usize] = Some(hit.part);
                }
            }
            let depths = band.depths.map(|depths| depths.concat());
            let depth = |n: usize| depths.as_ref().map(|depths| depths[n]);
            out.extend(parts.into_iter().enumerate().map(|(n, p)| (p, depth(n))));
        }
        out
    }

    /// Every probe of the target, one after the other, as the bands hold them.
    fn probes() -> impl Iterator<Item = ([usize; 2], usize)> {
        let texels = (0..SIDES[1]).flat_map(|row| (0..SIDES[0]).map(move |column| [column, row]));
        texels.flat_map(|texel| (0..PROBES).map(move |probe| (texel, probe)))
    }

    /// DRAW-53, DRAW-58, DRAW-72: the texels that a tube is not asked for are those that it does not reach,
    /// and it makes no difference in how many bands a target is painted.
    #[test]
    fn a_stroke_covers_what_the_ray_of_each_probe_meets() {
        let mut chance = Chance(7);
        let mut covered = 0;
        for _ in 0..60 {
            let rays = chance.rays();
            let strokes: Vec<Stroke> = (0..3).map(|_| chance.stroke(&rays)).collect();
            let far = rays.view.far;
            let asked: Shown = probes()
                .map(|(texel, probe)| {
                    let ray = rays.ray(texel, probe);
                    let of = strokes.iter().map(|stroke| {
                        let tubes = stroke.tubes.iter();
                        let met = tubes.filter_map(|tube| tube.depth(&rays.view, ray));
                        met.reduce(f32::min)
                    });
                    let of: Vec<Option<f32>> = of.collect();
                    let least = of.iter().flatten().copied().reduce(f32::min);
                    let last = of.iter().rposition(Option::is_some).map(|part| part as u32);
                    (last, least)
                })
                .collect();
            covered += asked.iter().filter(|(part, _)| part.is_some()).count();
            let shapes = [Shape::Strokes(strokes)];
            for rows in [1, 4, SIDES[1]] {
                let flat = shown(&rays, &shapes, rows, None);
                let deep = shown(&rays, &shapes, rows, Some(f32::INFINITY));
                let nearer = shown(&rays, &shapes, rows, Some(far));
                for (n, &(last, least)) in asked.iter().enumerate() {
                    assert_eq!(flat[n], (last, None));
                    assert_eq!(deep[n], (last, Some(least.unwrap_or(f32::INFINITY))));
                    let before = least.filter(|&depth| depth < far);
                    assert_eq!(
                        nearer[n],
                        (last.and(before.and(last)), Some(before.unwrap_or(far)))
                    );
                }
            }
        }
        assert!(covered > 1000, "{covered}");
    }

    /// DRAW-41, DRAW-47: as above, for triangles.
    #[test]
    fn a_triangle_covers_the_probes_inside_it() {
        let mut chance = Chance(11);
        let mut covered = 0;
        for _ in 0..200 {
            let rays = chance.rays();
            let corners = [(); 3].map(|()| chance.place(3.0));
            let triangle = Triangle::new(corners, &rays);
            let inside: Vec<bool> = probes()
                .map(|(texel, probe)| triangle.seen.covers(rays.place(texel, probe)))
                .collect();
            covered += inside.iter().filter(|&&inside| inside).count();
            let shapes = [Shape::Triangle(triangle)];
            for rows in [1, 4, SIDES[1]] {
                let flat = shown(&rays, &shapes, rows, None);
                let deep = shown(&rays, &shapes, rows, Some(f32::INFINITY));
                for (n, &inside) in inside.iter().enumerate() {
                    assert_eq!(flat[n].0.is_some(), inside);
                    assert_eq!(deep[n].0.is_some(), inside);
                    assert_eq!(deep[n].1.is_some_and(f32::is_finite), inside);
                }
            }
        }
        assert!(covered > 1000, "{covered}");
    }

    /// DRAW-41: four triangles that fill the target without a gap cover each probe once, also where it lies on
    /// an edge between two of them.
    #[test]
    fn triangles_that_share_an_edge_share_no_probe() {
        let mut chance = Chance(13);
        // Here the places of the probes are whole parts of 1/32 of the world.
        let sides = [16, 8];
        let rays = Rays::new(View::CANVAS, sides[0], sides[1]);
        for _ in 0..200 {
            let mut end = |x: f32| [x, chance.within(-16.0, 16.0).round() / 32.0, 0.0];
            let (a, b) = (end(-2.0), end(2.0));
            let corner = |x: f32, y: f32| [9.0 * x, 9.0 * y, 0.0];
            let triangles = [
                [a, b, corner(-1.0, 1.0)],
                [b, corner(1.0, 1.0), corner(-1.0, 1.0)],
                [a, b, corner(-1.0, -1.0)],
                [b, corner(1.0, -1.0), corner(-1.0, -1.0)],
            ];
            let triangles = triangles.map(|of| Triangle::new(of, &rays));
            for texel in (0..sides[0] * sides[1]).map(|n| [n % sides[0], n / sides[0]]) {
                for probe in 0..PROBES {
                    let at = rays.place(texel, probe);
                    let covers = triangles.iter().filter(|of| of.seen.covers(at)).count();
                    assert_eq!(covers, 1, "{a:?} {b:?} {at:?}");
                }
            }
        }
    }

    /// LETTER-36, LETTER-37: a picture covers a probe that its contours go around, as triangles of all their edges tell,
    /// also where it lies on one of them.
    #[test]
    fn a_picture_covers_the_probes_that_its_contours_go_around() {
        let mut chance = Chance(17);
        let mut covered = [0; 2];
        for n in 0..400 {
            let rays = Rays::new(View::CANVAS, SIDES[0], SIDES[1]);
            let place = |texel, probe| rays.place(texel, probe);
            // In each second one the corners have the places of probes, so that many lie on an edge.
            let on_a_probe = |[x, y]: [f32; 2]| {
                let texel = [x, y].map(|at| at.clamp(0.0, 0.99));
                let texel = [0, 1].map(|k| (texel[k] * SIDES[k] as f32) as usize);
                place(texel, texel[0] % PROBES)
            };
            let mut corner = || {
                let at = [(); 2].map(|()| chance.within(-0.3, 1.3));
                if n % 2 == 0 { at } else { on_a_probe(at) }
            };
            let mut contour = |k: usize| (0..k).map(|_| corner()).collect::<Vec<_>>();
            let contours = [contour(3 + n % 7), contour(4), contour(n % 4)];
            let turns = |at: [f32; 2]| -> i32 {
                let fans = contours.iter().filter(|contour| contour.len() > 2);
                let triangles = fans.flat_map(|contour| {
                    let sides = contour[1..].windows(2);
                    sides.map(|side| [contour[0], side[0], side[1]])
                });
                let turns = triangles.map(|[a, b, c]| {
                    let [[ax, ay], [bx, by], [cx, cy]] = [a, b, c].map(|of| of.map(f64::from));
                    let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
                    let is_inside = Polygon::new(&[a, b, c]).covers(at);
                    i32::from(is_inside) * if area > 0.0 { 1 } else { -1 }
                });
                turns.sum()
            };
            let inside: Vec<bool> = probes()
                .map(|(texel, probe)| turns(place(texel, probe)) != 0)
                .collect();
            covered[n % 2] += inside.iter().filter(|&&inside| inside).count();
            let plane = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
            let seen = vec![Seen::Picture(Region::new(&contours))];
            let shapes = [Shape::Letters(Letters::new(plane, seen))];
            for rows in [1, 4, SIDES[1]] {
                let flat = shown(&rays, &shapes, rows, None);
                for (n, &inside) in inside.iter().enumerate() {
                    assert_eq!(flat[n].0.is_some(), inside, "{contours:?} {n}");
                }
            }
        }
        assert!(covered.iter().all(|&count| count > 1000), "{covered:?}");
    }
}
