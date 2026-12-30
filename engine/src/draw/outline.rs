//! What a picture of a font covers in the space of the target (LETTER-36, LETTER-37): the probes that its contours go
//! around. They are exact, as those of a triangle are (`edge.rs`), so that a probe on a contour lies on one side of it.

use std::ops::Range;

use super::bound::texels;
use super::edge::Edge;
use super::paint::{MANY, ONE, shared};
use super::vector::is_finite;
use super::view::Rays;

/// A piece of a contour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    /// It goes from the lower end to the upper one, so that what lies to the right of it is on its inner side.
    edge: Edge,
    /// The rows between its ends: the upper one is among them, the lower one is not. So a level piece has none, and what
    /// lies on an upper edge is inside, and what lies on a lower one is not.
    rows: [f32; 2],
    /// How often the contours go around a place more where they pass on its left here: once, or once less.
    turns: i32,
}

/// Where a contour passes between the probes of a row: the row, the first column of probes behind it, and how often the
/// contours go around those more.
type Passes = (u32, u32, i32);

/// What closed contours go around. Without a corner, or with one that is not finite (FINITE-20), it covers nothing.
#[derive(Clone, Debug, Default)]
pub(crate) struct Region {
    pieces: Vec<Piece>,
    least: [f32; 2],
    greatest: [f32; 2],
    /// How long all pieces are from row to row together, in heights of the target.
    tall: f32,
}

impl Region {
    pub(super) fn new(contours: &[Vec<[f32; 2]>]) -> Region {
        let corners = || contours.iter().flatten().copied();
        if !corners().all(is_finite) {
            return Region::default();
        }
        let end = |pick: fn(f32, f32) -> f32| {
            [0, 1].map(|n| {
                let of = corners().map(|corner| corner[n]).reduce(pick);
                of.unwrap_or_default()
            })
        };
        let mut region = Region {
            pieces: Vec::with_capacity(contours.iter().map(Vec::len).sum()),
            least: end(f32::min),
            greatest: end(f32::max),
            tall: 0.0,
        };
        for contour in contours {
            let mut from = contour.last().copied().unwrap_or_default();
            for &to in contour {
                let (upper, lower, turns) = match to[1] > from[1] {
                    true => (from, to, 1),
                    false => (to, from, -1),
                };
                if upper[1] < lower[1] {
                    region.tall += lower[1] - upper[1];
                    region.pieces.push(Piece {
                        edge: Edge::new(lower, upper),
                        rows: [upper[1], lower[1]],
                        turns,
                    });
                }
                from = to;
            }
        }
        region
    }

    /// The columns and the rows of the texels that it can cover.
    pub(super) fn reach(&self, rays: &Rays) -> [Range<usize>; 2] {
        if self.pieces.is_empty() {
            return [0..0, 0..0];
        }
        [(0, rays.width), (1, rays.height)]
            .map(|(n, side)| texels(self.least[n].into(), self.greatest[n].into(), side))
    }

    /// How much there is to look at in so many rows of texels: each piece, and where it passes a row of probes.
    pub(super) fn passes(&self, rays: &Rays, rows: usize) -> usize {
        let count = self.pieces.len();
        let all = 5.0 * f64::from(self.tall) * rays.height as f64;
        count.saturating_add(count.saturating_mul(5 * rows).min(all as usize))
    }

    /// Adds the probes that it covers to those of a field of texels, row by row, with these columns and rows.
    pub(super) fn cover(
        &self,
        rays: &Rays,
        [across, down]: [&Range<usize>; 2],
        wanted: u32,
        there: &mut [u32],
    ) {
        let [columns, rows] = self.reach(rays);
        let (columns, rows) = (shared(&columns, across), shared(&rows, down));
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        let mut passes: Vec<Passes> = Vec::new();
        for (probes, is_middle) in [(MANY, false), (ONE, true)] {
            if wanted & probes == 0 {
                continue;
            }
            let (x, y) = (rays.across(is_middle), rays.down(is_middle));
            let each = x.of_a_texel;
            let [columns, rows] =
                [&columns, &rows].map(|texels| texels.start * each..texels.end * each);
            passes.clear();
            for piece in &self.pieces {
                let begin = y.first_from(piece.rows[0], &rows);
                let end = y.first_from(piece.rows[1], &(begin..rows.end));
                for row in begin..end {
                    let level = y.place(row);
                    let is_right = |column: usize| piece.edge.inside(x.place(column), level);
                    let near = x.first_from(piece.edge.across(level), &columns);
                    let column = first(near, &columns, is_right);
                    if column < columns.end {
                        passes.push((row as u32, column as u32, piece.turns));
                    }
                }
            }
            passes.sort_unstable();
            for row in passes.chunk_by(|a, b| a.0 == b.0) {
                let (texel, probe) = (row[0].0 as usize / each, row[0].0 as usize % each);
                let begin = (texel - down.start) * across.len();
                let there = &mut there[begin..begin + across.len()];
                let ends = row.iter().skip(1).map(|pass| pass.1 as usize);
                let mut turns = 0;
                for (pass, end) in row.iter().zip(ends.chain([columns.end])) {
                    turns += pass.2;
                    if turns == 0 {
                        continue;
                    }
                    let begin = pass.1 as usize;
                    if begin == end {
                        continue;
                    }
                    // Of the first texel and of the last one maybe only some of its columns, of those between them all.
                    let some = |columns: Range<usize>| match is_middle {
                        true => ONE & wanted,
                        false => {
                            let of_the_row = (1 << columns.end) - (1 << columns.start);
                            (of_the_row << (probe * each)) & wanted
                        }
                    };
                    let [first, last] = [begin, end].map(|column| column / each - across.start);
                    let [from, to] = [begin % each, end % each];
                    if first == last {
                        there[first] |= some(from..to);
                        continue;
                    }
                    there[first] |= some(from..each);
                    let whole = some(0..each);
                    let between = &mut there[first + 1..last];
                    between.iter_mut().for_each(|probes| *probes |= whole);
                    if to > 0 {
                        there[last] |= some(0..to);
                    }
                }
            }
        }
    }
}

/// The first of these numbers for which this holds, as it does for each one behind that; its end where it holds for
/// none. It lies near to `near`.
fn first(near: usize, range: &Range<usize>, holds: impl Fn(usize) -> bool) -> usize {
    let mut first = near.clamp(range.start, range.end);
    while first < range.end && !holds(first) {
        first += 1;
    }
    while first > range.start && holds(first - 1) {
        first -= 1;
    }
    first
}

/// The probes along a side of a target: of each texel the four of its field, or its middle.
#[derive(Clone, Copy)]
pub(super) struct Along<'r, P> {
    /// Those of a texel stand side by side, its middle behind them.
    places: &'r [P],
    of: fn(&P) -> f32,
    is_middle: bool,
    of_a_texel: usize,
}

impl<'r, P> Along<'r, P> {
    pub(super) fn new(places: &'r [P], of: fn(&P) -> f32, is_middle: bool) -> Along<'r, P> {
        Along {
            places,
            of,
            is_middle,
            of_a_texel: if is_middle { 1 } else { 4 },
        }
    }

    fn place(&self, probe: usize) -> f32 {
        let at = match self.is_middle {
            true => 5 * probe + 4,
            false => probe / 4 * 5 + probe % 4,
        };
        (self.of)(&self.places[at])
    }

    /// The first of these probes that does not lie before this place.
    fn first_from(&self, place: f32, range: &Range<usize>) -> usize {
        let count = self.places.len() / 5 * self.of_a_texel;
        // The middle of a texel, or of a quarter of it.
        let near = (f64::from(place) * count as f64 - 0.5).ceil() as usize;
        first(near, range, |probe| self.place(probe) >= place)
    }
}
