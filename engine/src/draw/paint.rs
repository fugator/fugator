//! Painting (DRAW-40, DRAW-43): which probes of a target each shape covers, one shape after the other,
//! and how its values mix into them. A target is painted in bands of rows, so that the seventeen
//! probes of a texel are held only for a few texels at once.

use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use super::bound::Certain;
use super::edge::Polygon;
use super::letters::{Letters, Seen};
use super::rows::ByRows;
use super::stroke::{Passed, Stroke};
use super::triangle::{Plane, Triangle};
use super::tube::Tube;
use super::view::{MIDDLE, PROBES, Rays};
use crate::row::Row;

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
    fn work_of_a_hit(&self, part: u32) -> usize {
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

/// The texels of a band for which something is kept, in the order in which they came.
pub(crate) struct Touched {
    /// The place of each texel of the band among them, [`NONE`] for one that is not.
    places: Vec<u32>,
    texels: Vec<usize>,
}

/// No place.
const NONE: u32 = u32::MAX;

impl Touched {
    pub(crate) fn new(texels: usize) -> Touched {
        Touched {
            places: vec![NONE; texels],
            texels: Vec::new(),
        }
    }

    pub(crate) fn texels(&self) -> &[usize] {
        &self.texels
    }

    /// Of how many texels.
    pub(crate) fn of(&self) -> usize {
        self.places.len()
    }

    /// The place of a texel among them, if it has one.
    pub(crate) fn known(&self, texel: usize) -> Option<usize> {
        let place = self.places[texel];
        (place != NONE).then_some(place as usize)
    }

    /// The place of a texel among them, which it takes now if it has none.
    pub(crate) fn place(&mut self, texel: usize) -> usize {
        let place = &mut self.places[texel];
        if *place == NONE {
            *place = self.texels.len() as u32;
            self.texels.push(texel);
        }
        *place as usize
    }
}

/// The depth of each probe of each texel of a band so far (DRAW-47).
pub(crate) struct Depths {
    /// That of each texel before, which all its probes have until a shape lies before one of them.
    before: Row<f32>,
    touched: Touched,
    /// Those of the probes of the touched texels.
    probes: Vec<[f32; PROBES]>,
}

impl Depths {
    pub(crate) fn new(before: Row<f32>) -> Depths {
        Depths {
            touched: Touched::new(before.len()),
            before,
            probes: Vec::new(),
        }
    }

    fn of(&self, texel: usize, probe: usize) -> f32 {
        match self.touched.known(texel) {
            Some(place) => self.probes[place][probe],
            None => self.before[texel],
        }
    }

    fn set(&mut self, texel: usize, probe: usize, depth: f32) {
        let place = self.touched.place(texel);
        if place == self.probes.len() {
            self.probes.push([self.before[texel]; PROBES]);
        }
        self.probes[place][probe] = depth;
    }

    /// The least depth of the sixteen of each texel (DRAW-49).
    pub(crate) fn least(mut self) -> Row<f32> {
        for (&texel, probes) in self.touched.texels.iter().zip(&self.probes) {
            self.before[texel] = least(probes);
        }
        self.before
    }
}

/// A few rows of a target, while the shapes cover them one after the other.
pub(crate) struct Band {
    /// How many columns the target has.
    pub(crate) width: usize,
    pub(crate) rows: Range<usize>,
    /// The columns that strokes cover; elsewhere nothing changes, if these are not all.
    pub(crate) columns: Range<usize>,
    /// The probes that some field or the depth uses, a bit for each.
    pub(crate) wanted: u32,
    /// The depths so far, where the target has some.
    pub(crate) depths: Option<Depths>,
    /// How many of the shapes have covered it.
    pub(crate) shapes: usize,
    /// What the shapes so far mix in, in their order.
    pub(crate) hits: Vec<Hit>,
    /// For each hit of strokes the place on its centre line.
    pub(crate) passed: Vec<Passed>,
    /// How many steps it took to cover it until its hits wait for their values; none before that.
    pub(crate) covered: Option<usize>,
}

/// So many texels wait for their values before these are computed.
const HITS: usize = 1 << 16;

/// How many texels are painted at once, as far as a row has not more: each has seventeen probes.
const IN_A_BAND: usize = 1 << 14;

/// How many rows of so many texels are painted at once.
pub(crate) fn rows_of_a_band(width: usize) -> usize {
    (IN_A_BAND / width).max(1)
}

/// How much work it is to cover a target by the signs of a text, each in the bands that it reaches, in steps of the engine.
pub(crate) fn work_of_the_signs(rays: &Rays, text: &Letters, wanted: u32) -> usize {
    let at_once = rows_of_a_band(rays.width);
    let signs = text.seen.iter().map(|seen| {
        let [_, rows] = seen.reach(rays);
        let bands = rows.start / at_once..rows.end.div_ceil(at_once);
        let work = bands.map(|band| {
            let rows = band * at_once..rays.height.min((band + 1) * at_once);
            Band::new(rays.width, rows, wanted, None).work_of_a_sign(rays, seen)
        });
        work.fold(0, usize::saturating_add)
    });
    signs.fold(0, usize::saturating_add)
}

/// Lets the next shapes cover those of these bands whose hits do not wait yet, on so many threads: a band has nothing to do
/// with another. None makes more steps than are left by more than one shape. Where it is known which shapes reach which rows,
/// a band looks at no other one.
pub(crate) fn cover(
    bands: Vec<&mut Band>,
    (rays, shapes, by_rows): (&Rays, &[Shape], Option<&ByRows>),
    left: usize,
    threads: usize,
) {
    let threads = threads.min(bands.len());
    let waiting = Mutex::new(bands.into_iter());
    let next = || {
        waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .next()
    };
    let work = || {
        while let Some(band) = next() {
            band.go_on(rays, shapes, by_rows, left);
        }
    };
    if threads < 2 {
        return work();
    }
    std::thread::scope(|scope| {
        for _ in 1..threads {
            // Without that thread the others do its work.
            let _ = std::thread::Builder::new().spawn_scoped(scope, work);
        }
        work();
    });
}

impl Band {
    /// A band of these rows before the first shape covers it.
    pub(crate) fn new(
        width: usize,
        rows: Range<usize>,
        wanted: u32,
        depths: Option<Depths>,
    ) -> Band {
        Band {
            width,
            rows,
            columns: 0..width,
            wanted,
            depths,
            shapes: 0,
            hits: Vec::new(),
            passed: Vec::new(),
            covered: None,
        }
    }

    /// Lets the next shapes cover it until enough texels wait for their values.
    fn go_on(&mut self, rays: &Rays, shapes: &[Shape], by_rows: Option<&ByRows>, left: usize) {
        if self.covered.is_some() {
            return;
        }
        let those = by_rows.and_then(|of| of.of_the_band(&self.rows));
        let mut those = those.map(|those| {
            let first = those.partition_point(|&number| (number as usize) < self.shapes);
            those[first..].iter()
        });
        let mut steps: usize = 0;
        while self.shapes < shapes.len() && self.hits.len() < HITS && steps <= left {
            if let Some(those) = &mut those {
                // Each that reaches nothing here counts as one step.
                let next = those.next().map_or(shapes.len(), |&number| number as usize);
                steps = steps.saturating_add(next - self.shapes);
                self.shapes = next;
                if next == shapes.len() {
                    break;
                }
            }
            let shape = &shapes[self.shapes];
            steps = steps.saturating_add(self.work(rays, shape));
            if steps <= left {
                self.cover(rays, self.shapes as u32, shape);
                self.shapes += 1;
            }
        }
        let hits = self.hits.iter();
        let work = hits.map(|hit| shapes[hit.shape as usize].work_of_a_hit(hit.part));
        steps = work.fold(steps, usize::saturating_add);
        if steps <= left {
            for hit in &self.hits {
                if let Shape::Strokes(strokes) = &shapes[hit.shape as usize] {
                    let passed = strokes[hit.part as usize].passed(self.texel(hit), rays);
                    self.passed
                        .push(passed.expect("what covers a probe has a piece"));
                }
            }
        }
        self.covered = Some(steps);
    }

    /// Its hits, which have their values, for the next shapes.
    pub(crate) fn take_hits(&mut self) -> Vec<Hit> {
        self.passed.clear();
        self.covered = None;
        std::mem::take(&mut self.hits)
    }

    /// How much work it is to cover a target of so many rows by these shapes, if it were one such band.
    pub(crate) fn work_of_all(&self, rows: usize, rays: &Rays, shapes: &[Shape]) -> usize {
        let whole = Band::new(self.width, 0..rows, self.wanted, None);
        let work = shapes.iter().map(|shape| whole.work(rays, shape));
        work.fold(0, usize::saturating_add)
    }

    /// Covers the probes of the band by the next shape.
    fn cover(&mut self, rays: &Rays, index: u32, shape: &Shape) {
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
        let [across, down] = letters.reach(rays, &self.rows);
        let there = letters.cover(rays, [&across, &down], self.wanted);
        for (place, probes) in there.into_iter().enumerate().filter(|(_, of)| *of != 0) {
            let texel = [
                across.start + place % across.len(),
                down.start + place / across.len(),
            ];
            self.hit(rays, shape, &letters.plane, texel, probes);
        }
    }

    fn cover_by_strokes(&mut self, rays: &Rays, shape: u32, strokes: &[Stroke]) {
        let parts = strokes.iter().zip(0u32..);
        let tubes =
            parts.flat_map(|(stroke, part)| stroke.tubes.iter().map(move |tube| (part, tube)));
        let within = self.columns.clone();
        let columns_of = |tube: &Tube| shared(&tube.columns(), &within);
        let reach = |tube: &Tube| !shared(&tube.rows(), &self.rows).is_empty();
        let in_band = tubes.filter(|(_, tube)| reach(tube) && !columns_of(tube).is_empty());
        let in_band: Vec<(u32, &Tube)> = in_band.collect();
        let mut found: Vec<(u32, u32)> = Vec::new();
        for row in self.rows.clone() {
            let in_row = in_band
                .iter()
                .filter(|(_, tube)| tube.rows().contains(&row));
            let in_row: Vec<(u32, &Tube)> = in_row.copied().collect();
            let mut next: Vec<usize> = (0..in_row.len()).collect();
            let columns = |tube: usize| columns_of(in_row[tube].1);
            next.sort_by_key(|&tube| columns(tube).start);
            let mut next = next.into_iter().peekable();
            // The tubes that a ray through this column can meet, in their order.
            let mut here: Vec<usize> = Vec::new();
            let mut near: Vec<(u32, &Tube)> = Vec::new();
            let mut column = 0;
            loop {
                here.retain(|&tube| column < columns(tube).end);
                if here.is_empty() {
                    let Some(&tube) = next.peek() else { break };
                    column = column.max(columns(tube).start);
                }
                while let Some(tube) = next.next_if(|&tube| columns(tube).start <= column) {
                    here.insert(here.partition_point(|&other| other < tube), tube);
                }
                near.clear();
                near.extend(here.iter().map(|&tube| in_row[tube]));
                let texel = [column, row];
                found.clear();
                match self.depths {
                    Some(_) => self.nearer_parts(rays, texel, &mut near, &mut found),
                    None => last_parts(rays, texel, self.wanted, &near, &mut found),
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

    /// Where the shape with these tubes lies before what is there: the last part whose tubes the ray through a probe
    /// meets, with its probes.
    fn nearer_parts(
        &mut self,
        rays: &Rays,
        texel: [usize; 2],
        tubes: &mut Vec<(u32, &Tube)>,
        found: &mut Vec<(u32, u32)>,
    ) {
        let view = &rays.view;
        let middle = rays.ray(texel, MIDDLE);
        tubes.retain(|(_, tube)| tube.certain(middle) != Some(Certain::Outside));
        for probe in each(self.wanted) {
            let ray = rays.ray(texel, probe as usize);
            let (mut last, mut least) = (None, f32::INFINITY);
            for (part, tube) in tubes.iter() {
                if let Some(depth) = tube.depth(view, ray) {
                    (last, least) = (Some(*part), if depth < least { depth } else { least });
                }
            }
            let Some(last) = last else { continue };
            if self.nearer(texel, probe, least) {
                match found.iter_mut().find(|(part, _)| *part == last) {
                    Some((_, probes)) => *probes |= 1 << probe,
                    None => found.push((last, 1 << probe)),
                }
            }
        }
    }

    /// How much work it is to cover the band by a shape, in steps of the engine: at most as many as the texels
    /// that it can reach ask for.
    fn work(&self, rays: &Rays, shape: &Shape) -> usize {
        let probes = self.wanted.count_ones() as usize;
        match shape {
            Shape::Triangle(triangle) => self.work_of_a_polygon(rays, &triangle.seen),
            Shape::Letters(letters) => {
                let [across, down] = letters.reach(rays, &self.rows);
                let texels = 1 + across.len() * down.len();
                let work = letters
                    .seen
                    .iter()
                    .map(|seen| self.work_of_a_sign(rays, seen));
                work.fold(texels, usize::saturating_add)
            }
            Shape::Strokes(strokes) => {
                let tubes = strokes.iter().flat_map(|stroke| &stroke.tubes);
                let work = tubes.map(|tube| {
                    let rows = shared(&tube.rows(), &self.rows).len();
                    let columns = shared(&tube.columns(), &self.columns).len();
                    self.rows.len() + STEPS_OF_A_TUBE * probes * rows * columns
                });
                work.fold(1, usize::saturating_add)
            }
        }
    }

    fn work_of_a_polygon(&self, rays: &Rays, seen: &Polygon) -> usize {
        let probes = self.wanted.count_ones() as usize;
        let [columns, rows] = seen.reach(rays);
        let (columns, rows) = (columns.len(), shared(&rows, &self.rows).len());
        let each_probe = if self.depths.is_some() {
            columns * rows
        } else {
            2 * (columns + rows)
        };
        1 + 2 * columns * rows + STEPS_OF_AN_EDGE * probes * each_probe
    }

    fn work_of_a_sign(&self, rays: &Rays, seen: &Seen) -> usize {
        match seen {
            Seen::Box(seen) => self.work_of_a_polygon(rays, seen),
            Seen::Picture(seen) => {
                let [columns, rows] = seen.reach(rays);
                let rows = shared(&rows, &self.rows).len();
                1 + 2 * columns.len() * rows + STEPS_OF_AN_EDGE * seen.passes(rays, rows)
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
        let nearer = depth < depths.of(place, probe as usize);
        if nearer {
            depths.set(place, probe as usize, depth);
        }
        nearer
    }
}

/// Which of these probes of a texel lie on what is seen of a shape.
pub(super) fn covered(seen: &Polygon, rays: &Rays, texel: [usize; 2], probes: u32) -> u32 {
    match seen.covers_all(rays.texel(texel)) {
        Some(true) => probes,
        Some(false) => 0,
        None => each(probes)
            .filter(|&probe| seen.covers(rays.place(texel, probe as usize)))
            .fold(0, |all, probe| all | 1 << probe),
    }
}

/// The last part whose tubes the ray through a probe meets, with its probes, for all of these.
fn last_parts(
    rays: &Rays,
    texel: [usize; 2],
    wanted: u32,
    tubes: &[(u32, &Tube)],
    found: &mut Vec<(u32, u32)>,
) {
    let view = &rays.view;
    let middle = rays.ray(texel, MIDDLE);
    let mut open = wanted;
    let mut at_the_edge: Vec<&Tube> = Vec::new();
    for part in tubes.chunk_by(|a, b| a.0 == b.0).rev() {
        at_the_edge.clear();
        let mut met = 0;
        for (_, tube) in part {
            match tube.certain(middle) {
                Some(Certain::Outside) => {}
                Some(Certain::Inside) => {
                    met = open;
                    break;
                }
                None => at_the_edge.push(tube),
            }
        }
        for probe in each(open & !met) {
            let ray = rays.ray(texel, probe as usize);
            if at_the_edge.iter().any(|tube| tube.meets(view, ray)) {
                met |= 1 << probe;
            }
        }
        if met != 0 {
            found.push((part[0].0, met));
        }
        open &= !met;
        if open == 0 {
            break;
        }
    }
    // The one with the first probe comes first.
    found.sort_by_key(|(_, probes)| probes.trailing_zeros());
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

    /// Mixes a value into what a probe holds of one channel. `:over` lets through what the opacity of a colour leaves, and
    /// replaces a value of any other type, for which this is None.
    pub(crate) fn mixed(self, onto: f32, value: f32, through: Option<f32>) -> f32 {
        match (self, through) {
            (Blend::Over, Some(through)) => value + onto * through,
            (Blend::Over, None) | (Blend::Replace, _) => value,
            (Blend::Add, _) => onto + value,
            // As `max` does (FINITE-23).
            (Blend::Max, _) if value < onto || value.is_nan() => onto,
            (Blend::Max, _) => value,
        }
    }

    /// Mixes a value into some probes of a texel, channel by channel.
    pub(crate) fn mix(
        self,
        probes: u32,
        onto: &mut [[f32; MIDDLE]],
        value: &[f32],
        through: Option<f32>,
    ) {
        // All sixteen at once take less time than one after the other.
        let is_hit: [bool; MIDDLE] = std::array::from_fn(|probe| probes >> probe & 1 == 1);
        for (onto, &value) in onto.iter_mut().zip(value) {
            for (onto, is_hit) in onto.iter_mut().zip(is_hit) {
                let mixed = self.mixed(*onto, value, through);
                *onto = if is_hit { mixed } else { *onto };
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
fn least(depths: &[f32; PROBES]) -> f32 {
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
    use super::super::vector::V3;
    use super::super::view::{Camera, View};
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
        let depths = depths.map(|far| Depths::new(Row::all(far, SIDES[0] * rows.len())));
        Band::new(SIDES[0], rows, MANY | ONE, depths)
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
            let depths = band.depths.as_ref();
            let depth = |n: usize| depths.map(|depths| depths.of(n / PROBES, n % PROBES));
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

    /// Strokes of very different sizes, near and far, across the view and along it, seen in the plane or by a camera:
    /// the rays, and the points of a stroke.
    fn any_stroke(chance: &mut Chance, points: usize) -> (Rays, Vec<Point>) {
        let is_flat = chance.within(0.0, 1.0) < 0.5;
        let [across, down] =
            [(); 2].map(|()| 3 + (chance.within(0.0, 1.0).powi(3) * 60.0) as usize);
        let rays = match is_flat {
            true => Rays::new(View::CANVAS, across, down),
            false => {
                let view = chance.rays().view;
                Rays::new(view, across, down)
            }
        };
        let step = 2.0f32.powf(chance.within(-9.0, 1.0));
        let wide = 2.0f32.powf(chance.within(-9.0, 1.5));
        let deep = if chance.within(0.0, 1.0) < 0.3 {
            1.0
        } else {
            0.0
        };
        let mut place = chance.place(1.0);
        place[2] *= deep;
        // In one that stands still the places are the same but for their last digit.
        let stands = chance.within(0.0, 1.0) < 0.2;
        if stands {
            place = place.map(|x| x * (step * step).min(1.0));
        }
        let points = (0..points).map(|_| {
            let way = match stands {
                true => place.map(|x| x * chance.within(-1.5, 1.5) / 16777216.0),
                false => chance.place(step),
            };
            place = [
                place[0] + way[0],
                place[1] + way[1],
                place[2] + deep * way[2],
            ];
            Point {
                place,
                width: match stands {
                    true => wide,
                    false => wide * chance.within(0.7, 1.0),
                },
                color: [1.0; 4],
                length: 0.0,
            }
        });
        let points = points.collect();
        (rays, points)
    }

    /// DRAW-53: what the middle of a texel says of its probes is what each of them says, and most texels need no more.
    #[test]
    fn what_is_certain_holds_for_each_probe() {
        let mut chance = Chance(19);
        let mut counts = [0; 3];
        for _ in 0..2 * ROUNDS {
            let (rays, points) = any_stroke(&mut chance, 2);
            let stroke = Stroke::new(points, 0.0, &rays);
            let tube = &stroke.tubes[0];
            for texel in (0..rays.width * rays.height).map(|n| [n % rays.width, n / rays.width]) {
                let meets = |probe| tube.meets(&rays.view, rays.ray(texel, probe));
                let certain = tube.certain(rays.ray(texel, MIDDLE));
                let is_in = tube.columns().contains(&texel[0]) && tube.rows().contains(&texel[1]);
                match certain {
                    Some(Certain::Outside) => {
                        assert!(!(0..PROBES).any(meets), "{texel:?} {stroke:?}")
                    }
                    Some(Certain::Inside) => {
                        assert!((0..PROBES).all(meets), "{texel:?} {stroke:?}")
                    }
                    None => {}
                }
                assert!(is_in || !(0..PROBES).any(meets), "{texel:?} {stroke:?}");
                counts[certain.map_or(0, |of| 1 + of as usize)] += usize::from(is_in);
            }
        }
        println!("{counts:?}");
        assert!(counts.iter().all(|&count| count > 1000), "{counts:?}");
    }

    /// DRAW-66, DRAW-68: the place on the centre line that belongs to a texel is the one that is found by asking each piece.
    #[test]
    fn the_nearest_piece_is_the_nearest_of_all() {
        let mut chance = Chance(23);
        for n in 0..ROUNDS / 4 {
            let (rays, points) = any_stroke(&mut chance, 2 + n % 70);
            let stroke = Stroke::new(points, 0.0, &rays);
            for texel in (0..rays.width * rays.height).map(|n| [n % rays.width, n / rays.width]) {
                let (found, asked) = (
                    stroke.passed(texel, &rays),
                    stroke.passed_by_each(texel, &rays),
                );
                assert_eq!(found, asked, "{texel:?} {stroke:?}");
            }
        }
    }

    /// On several threads the bands get what they get on one, and what [`Band::go_on`] leaves for later comes in the next
    /// round.
    #[test]
    fn several_threads_cover_as_one_does() {
        let mut chance = Chance(29);
        for _ in 0..40 {
            let rays = Rays::new(View::CANVAS, 300, 40);
            let strokes =
                (0..5).map(|_| Shape::Strokes(vec![chance.stroke(&rays), chance.stroke(&rays)]));
            let shapes: Vec<Shape> = strokes.collect();
            let covered = |threads: usize| {
                let bands = (0..40)
                    .step_by(4)
                    .map(|row| Band::new(300, row..row + 4, MANY, None));
                let mut bands: Vec<Band> = bands.collect();
                cover(
                    bands.iter_mut().collect(),
                    (&rays, &shapes, None),
                    usize::MAX,
                    threads,
                );
                bands
            };
            for (one, other) in covered(1).iter().zip(covered(4)) {
                assert_eq!((one.shapes, one.covered), (5, other.covered));
                assert_eq!((&one.hits, &one.passed), (&other.hits, &other.passed));
                assert_eq!(one.hits.len(), one.passed.len());
            }
        }
        // Without a step left nothing is covered.
        let rays = Rays::new(View::CANVAS, 300, 40);
        let shapes = [Shape::Strokes(vec![chance.stroke(&rays)])];
        let mut band = Band::new(300, 0..40, MANY, None);
        cover(vec![&mut band], (&rays, &shapes, None), 0, 1);
        assert!(band.shapes == 0 && band.covered.is_some_and(|steps| steps > 0));
    }

    /// DRAW-41, DRAW-47: a band that looks only at the triangles that reach its rows gets what it gets from all of them, also
    /// where it goes on in a later round.
    #[test]
    fn a_band_needs_only_the_triangles_that_reach_it() {
        let mut chance = Chance(31);
        let (width, height) = (400, 400);
        let rows = rows_of_a_band(width);
        for round in 0..12 {
            let rays = Rays::new(View::CANVAS, width, height);
            // In some rounds more than what a band covers at once, and in each some that lie behind others.
            let size = [0.02, 0.3, 0.6][round % 3];
            let mut triangle = || {
                let at = chance.place(1.2);
                let corners = [(); 3].map(|()| {
                    let beside = chance.place(size);
                    std::array::from_fn(|n| at[n] + beside[n])
                });
                Shape::Triangle(Triangle::new(corners, &rays))
            };
            let shapes: Vec<Shape> = (0..[5000, 600, 200][round % 3])
                .map(|_| triangle())
                .collect();
            let by_rows = ByRows::of(&shapes, &rays, 1 + round % 4);
            let by_rows = by_rows.expect("they are many, and small");
            for start in (0..height).step_by(rows) {
                let rows = start..height.min(start + rows);
                let depths = || Depths::new(Row::all(f32::INFINITY, width * rows.len()));
                let band = || {
                    let depths = (round % 2 == 0).then(depths);
                    Band::new(width, rows.clone(), MANY | ONE, depths)
                };
                let (mut one, mut other) = (band(), band());
                while one.shapes < shapes.len() {
                    cover(vec![&mut one], (&rays, &shapes, None), usize::MAX, 1);
                    cover(
                        vec![&mut other],
                        (&rays, &shapes, Some(&by_rows)),
                        usize::MAX,
                        1,
                    );
                    let hits = [&mut one, &mut other].map(Band::take_hits);
                    assert_eq!(hits[0], hits[1]);
                    assert_eq!(one.shapes, other.shapes);
                }
                assert_eq!(
                    one.depths.map(Depths::least),
                    other.depths.map(Depths::least)
                );
            }
        }
        // Such rows are of two bands, and nobody knows which triangles reach them.
        let rays = Rays::new(View::CANVAS, width, height);
        let small = |n: usize| [0.0, 0.1, 0.2].map(|x| [x, 0.01 * n as f32 - x * x, 0.0]);
        let shapes = (0..200).map(|n| Shape::Triangle(Triangle::new(small(n), &rays)));
        let by_rows = ByRows::of(&shapes.collect::<Vec<_>>(), &rays, 1).expect("they are small");
        assert!(by_rows.of_the_band(&(rows - 1..rows + 1)).is_none());
        assert!(by_rows.of_the_band(&(rows..rows + 1)).is_some());
    }

    /// How many strokes a test tries.
    const ROUNDS: usize = 400;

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
