//! Where a picture may come out as another one than in the last tick, although most of its shapes have not changed: in the
//! tiles that a changed one reaches now or has reached then. A texel hangs on no shape that cannot cover it, so everywhere
//! else it holds what it held.

use std::ops::Range;

use super::paint::{Shape, shared};
use super::sheet::TILE;
use super::tube::Tube;
use super::view::Rays;

/// The columns and the rows of the texels around what a shape reaches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reach([Range<usize>; 2]);

impl Reach {
    /// Of strokes with one `id`; nothing for any other shape.
    pub(crate) fn of(shape: &Shape) -> Reach {
        let both = |a: Range<usize>, b: Range<usize>| a.start.min(b.start)..a.end.max(b.end);
        let reached = tubes(shape).map(|tube| [tube.columns(), tube.rows()]);
        let around = reached.reduce(|[a, b], [c, d]| [both(a, c), both(b, d)]);
        Reach(around.unwrap_or_default())
    }
}

/// For each row of tiles those from the first to the last one in which something changes.
#[derive(Clone, Debug)]
pub(crate) struct Changes {
    rows: Vec<Range<usize>>,
    /// How many columns and rows of texels there are.
    width: usize,
    height: usize,
}

impl Changes {
    /// Those that these strokes bring to the target of these rays.
    pub(crate) fn by<'s>(shapes: impl Iterator<Item = &'s Shape>, rays: &Rays) -> Changes {
        let mut changes = Changes {
            rows: vec![0..0; rays.height.div_ceil(TILE)],
            width: rays.width,
            height: rays.height,
        };
        for tube in shapes.flat_map(tubes) {
            let [columns, rows] = [tube.columns(), tube.rows()].map(in_tiles);
            for row in &mut changes.rows[rows] {
                *row = match Range::is_empty(row) {
                    true => columns.clone(),
                    false => row.start.min(columns.start)..row.end.max(columns.end),
                };
            }
        }
        changes
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.rows.iter().all(Range::is_empty)
    }

    /// Whether a shape that lies in there can cover something that changes.
    pub(crate) fn meet(&self, reach: &Reach) -> bool {
        let [columns, rows] = reach.0.clone().map(in_tiles);
        let mut met = self.rows[rows].iter();
        met.any(|tiles| !shared(tiles, &columns).is_empty())
    }

    /// The tiles of this row that change.
    pub(crate) fn tiles(&self, row: usize) -> Range<usize> {
        self.rows[row].clone()
    }

    /// The next rows of texels from this one on in which something changes, at most so many and all in one row of tiles, with
    /// their columns from the first to the last one that changes; none behind the last one.
    pub(crate) fn next(&self, row: usize, most: usize) -> Option<[Range<usize>; 2]> {
        let rows = (row / TILE..).zip(self.rows.get(row / TILE..)?);
        let (of_tiles, tiles) = rows.into_iter().find(|(_, tiles)| !tiles.is_empty())?;
        let begin = row.max(of_tiles * TILE);
        let end = self.height.min((of_tiles + 1) * TILE).min(begin + most);
        let columns = tiles.start * TILE..self.width.min(tiles.end * TILE);
        (begin < end).then_some([begin..end, columns])
    }
}

/// The pieces of strokes that some texel can meet.
fn tubes(shape: &Shape) -> impl Iterator<Item = &Tube> {
    let strokes = match shape {
        Shape::Strokes(strokes) => &strokes[..],
        Shape::Triangle(_) | Shape::Letters(_) => &[],
    };
    let tubes = strokes.iter().flat_map(|stroke| &stroke.tubes);
    tubes.filter(|tube| !tube.columns().is_empty() && !tube.rows().is_empty())
}

/// The rows or columns of tiles in which these texels lie.
pub(super) fn in_tiles(texels: Range<usize>) -> Range<usize> {
    match texels.is_empty() {
        true => 0..0,
        false => texels.start / TILE..(texels.end - 1) / TILE + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::{Changes, TILE};

    /// Whatever the rows are that are drawn at once: each texel of a tile that changes is drawn once, and no other.
    #[test]
    fn each_texel_that_changes_is_drawn_once() {
        let rows = [0..0, 1..3, 0..0, 0..4, 3..4, 0..0, 2..4];
        for (width, height) in [(30, 50), (32, 56), (25, 49)] {
            let changes = Changes {
                rows: rows.to_vec(),
                width,
                height,
            };
            for most in [1, 3, 8, 13, 100] {
                let mut times = vec![0; width * height];
                let mut from = 0;
                while let Some([rows, columns]) = changes.next(from, most) {
                    assert!(from <= rows.start && rows.len() <= most);
                    from = rows.end;
                    for row in rows {
                        let of_a_row = &mut times[row * width..][columns.clone()];
                        of_a_row.iter_mut().for_each(|times| *times += 1);
                    }
                }
                for (texel, times) in times.into_iter().enumerate() {
                    let [column, row] = [texel % width / TILE, texel / width / TILE];
                    assert_eq!(times, u32::from(rows[row].contains(&column)));
                }
            }
        }
    }
}
