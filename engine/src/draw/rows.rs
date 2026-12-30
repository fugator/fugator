//! Which of many triangles can cover something in the rows of a band ([`Band`](super::paint::Band)): found once for all bands
//! of a target, so that none of them looks at all triangles.

use std::ops::Range;

use super::paint::{Shape, rows_of_a_band};
use super::turns::{each, parts};
use super::view::Rays;

/// For so many shapes at least it is worth it.
const LEAST: usize = 64;

/// So many bands each shape reaches at most, on average. Beyond that each band looks at much of them all anyway.
const MOST: usize = 8;

/// So many shapes a thread looks at in one go.
const FOR_A_THREAD: usize = 4096;

pub(crate) struct ByRows {
    /// How many rows a band has.
    rows: usize,
    /// Where the shapes of each band begin among those of all bands, and behind the last band where they end.
    begins: Vec<usize>,
    /// The numbers of the shapes of one band after the other, of each in their order.
    shapes: Vec<u32>,
}

impl ByRows {
    /// None where each band shall look at all of them, as they are few, large or no triangles.
    pub(crate) fn of(shapes: &[Shape], rays: &Rays, threads: usize) -> Option<ByRows> {
        let rows = rows_of_a_band(rays.width);
        let bands = rays.height.div_ceil(rows);
        if shapes.len() < LEAST || bands < 2 {
            return None;
        }
        let reached = parts(shapes.len(), FOR_A_THREAD).collect();
        let reached = each(reached, threads, |of| {
            let bands = shapes[of].iter().map(|shape| {
                let Shape::Triangle(triangle) = shape else {
                    return None;
                };
                let [columns, reached] = triangle.seen.reach(rays);
                Some(match reached.is_empty() || columns.is_empty() {
                    true => 0..0,
                    false => reached.start / rows..reached.end.div_ceil(rows),
                })
            });
            bands.collect::<Option<Vec<_>>>()
        })?;
        let reached = reached.concat();
        let mut begins = vec![0; bands + 1];
        for band in reached.iter().flat_map(Clone::clone) {
            begins[band + 1] += 1;
        }
        for band in 0..bands {
            begins[band + 1] += begins[band];
        }
        if begins[bands] > MOST.saturating_mul(shapes.len()) {
            return None;
        }
        let (mut next, mut of) = (begins.clone(), vec![0; begins[bands]]);
        for (number, bands) in (0u32..).zip(&reached) {
            for band in bands.clone() {
                of[next[band]] = number;
                next[band] += 1;
            }
        }
        Some(ByRows {
            rows,
            begins,
            shapes: of,
        })
    }

    /// The numbers of the shapes that can reach these rows; none where they are not of one band.
    pub(super) fn of_the_band(&self, rows: &Range<usize>) -> Option<&[u32]> {
        let band = rows.start / self.rows;
        let is_one = rows.end <= (band + 1) * self.rows;
        is_one.then(|| &self.shapes[self.begins[band]..self.begins[band + 1]])
    }
}
