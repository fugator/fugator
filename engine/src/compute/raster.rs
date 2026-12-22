//! Rasters (`67-rasters`): the sizes that `rel` and `vox` give.

use super::cells::Key;
use super::{Walk, put};
use crate::Size;
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Extent};

/// The reason to stop at a size of more texels in one direction than the engine counts.
const LARGE: &str = "larger sizes than the engine counts";

/// The largest side of a size of reference that a `Float` holds exactly, and so does every
/// smaller one.
const MOST_IN_A_FLOAT: u32 = 1 << 24;

impl Walk<'_, '_> {
    /// The size that `(rel k)` or `(vox x y z)` gives begins once its arguments are computed.
    pub(super) fn begin_size(
        &mut self,
        at: Key,
        sides: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if sides
            .iter()
            .any(|&side| !self.has((instance, side), active))
        {
            return Ok(false);
        }
        let columns = sides.iter().map(|&side| self.computed((instance, side)));
        let columns: Vec<&Data> = columns.map(|column| &column.data).collect();
        let mut extents = vec![Extent::default(); active.len()];
        for (lane, _) in active.iter().enumerate().filter(|&(_, &a)| a) {
            extents[lane] = match columns[..] {
                [Data::Float(k)] => self.of_reference(k[lane])?,
                [Data::Int(x), Data::Int(y), Data::Int(z)] => {
                    // RASTER-20: a side under 1 counts as 1.
                    let side = |of: &[i32]| u32::try_from(of[lane]).map_or(1, |n| n.max(1));
                    Extent::of(&[side(x), side(y), side(z)])
                }
                _ => unreachable!("the checker gives a size its sides"),
            };
        }
        put(self.extents.entry(at).or_default(), &extents, active);
        Ok(true)
    }

    /// RASTER-18: the size of reference times `k` in each direction, computed in binary32, rounded
    /// down, at least 1.
    fn of_reference(&self, k: f32) -> Result<Extent, &'static str> {
        let Size::Of(width, height) = self.size else {
            unreachable!("without a size of reference it is an error (RASTER-17)")
        };
        let mut sides = [0; 2];
        for (side, of) in sides.iter_mut().zip([width, height]) {
            if of > MOST_IN_A_FLOAT {
                return Err(LARGE);
            }
            let product = of as f32 * k;
            if !product.is_finite() {
                return Err(NON_FINITE);
            }
            let down = product.floor().max(1.0);
            if down >= u32::MAX as f32 {
                return Err(LARGE);
            }
            *side = down as u32;
        }
        Ok(Extent::of(&sides))
    }

    pub(super) fn compute_size(&self, at: Key, active: Vec<bool>) -> Column {
        Column::new(Data::Size(self.extents[&at].clone()), active)
    }
}
