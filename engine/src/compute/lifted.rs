//! What is lifted over rasters (`67-rasters`, "Lifting"): an operator and a `select` compute for each
//! texel of the common size of their rasters, with the texel at the same place of each and with a
//! value of the CPU for every one (RASTER-30, RASTER-35). A `defop` does so in instances
//! (`compute/raster.rs`). Where a device computes the texels, all of them become kernels.

use std::ops::Range;
use std::rc::Rc;

use super::raster::AT_ONCE;
use super::{Walk, operators};
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Extent, Raster};
use crate::op::Op;

/// The reason to stop where rasters of two sizes meet and only the tick says so. The expression fails
/// then (RASTER-24), and no rule says what a program gives in which one does (box `failure` of
/// `50-fn`). An `append` over them stops for it too: whether they are of one type, no rule says.
pub(super) const SIZES: &str = "sizes that differ in a tick";

/// The question of the model where one of them comes from a cell: whether it takes the size of the
/// other (RASTER-58 to RASTER-60).
const RESIZED: &str = "NR-84";

/// What computes a texel from those of its arguments.
#[derive(Clone, Copy)]
pub(super) enum Texel {
    Operator(Op),
    Select,
}

impl Walk<'_, '_, '_> {
    /// A `select` over these arguments: over rasters one of its own (RASTER-35), over values on the GPU
    /// one of them.
    pub(super) fn compute_select(
        &mut self,
        instance: usize,
        args: &[usize; 3],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let columns = args.map(|k| self.computed((instance, k)));
        if columns.iter().any(|of| matches!(of.data, Data::Raster(_))) {
            return self.compute_lifted(instance, Texel::Select, args, active);
        }
        let [condition, a, b] = columns;
        let Data::Bool(condition) = &condition.data else {
            unreachable!("the checker gives the condition of a select the type Bool")
        };
        Ok(Column::select(condition, Some(a), Some(b), &active))
    }

    /// An operator or a `select` over these arguments, of which one is a raster.
    pub(super) fn compute_lifted(
        &mut self,
        instance: usize,
        of: Texel,
        args: &[usize],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let mut rasters = vec![Raster::none(); active.len()];
        for (lane, _) in active.iter().enumerate().filter(|&(_, &a)| a) {
            let args = args.iter().map(|&k| (instance, k));
            let size = self.common_size(args.clone().map(|at| self.computed(at)), lane)?;
            self.count(size)?;
            let args: Vec<&Column> = args.map(|at| self.computed(at)).collect();
            if self.turn.device.is_none() {
                rasters[lane] = lifted(of, &args, lane, size)?;
                continue;
            }
            let ready = match of {
                Texel::Operator(op) => self.kernel_of_an_operator(op, &args, lane)?,
                Texel::Select => self.kernel_of_a_select(&args, lane)?,
            };
            rasters[lane] = self.texels_of_the_device(&ready, size)?;
        }
        Ok(Column::new(Data::Raster(rasters), active))
    }

    /// The size of the rasters among these arguments in this lane (RASTER-24, RASTER-25).
    pub(super) fn common_size<'c>(
        &self,
        args: impl Iterator<Item = &'c Column>,
        lane: usize,
    ) -> Result<Extent, &'static str> {
        let rasters = args.filter_map(|column| match &column.data {
            Data::Raster(rasters) => Some(&rasters[lane]),
            _ => None,
        });
        let rasters: Vec<&Raster> = rasters.collect();
        let size = rasters.first().expect("one of them is a raster").size;
        if rasters.iter().all(|other| other.size == size) {
            return Ok(size);
        }
        Err(match rasters.iter().any(|raster| raster.held) {
            true => RESIZED,
            false => SIZES,
        })
    }
}

/// The raster of this size that comes from the arguments in one lane, computed in parts.
fn lifted(of: Texel, args: &[&Column], lane: usize, size: Extent) -> Result<Raster, &'static str> {
    let count = size.texels() as usize;
    let mut texels: Option<Data> = None;
    for first in (0..count).step_by(AT_ONCE) {
        let part = first..count.min(first + AT_ONCE);
        let active = vec![true; part.len()];
        let args = args.iter().map(|arg| texels_of(arg, lane, part.clone()));
        let args: Vec<Column> = args.collect();
        let column = match of {
            Texel::Operator(op) => operators::apply(op, &args.iter().collect::<Vec<_>>(), active),
            Texel::Select => {
                let [condition, a, b] = &args[..] else {
                    unreachable!("a select has three arguments")
                };
                let Data::Bool(condition) = &condition.data else {
                    unreachable!("the checker gives the condition of a select the type Bool")
                };
                Column::select(condition, Some(a), Some(b), &active)
            }
        };
        if !column.is_finite() {
            return Err(NON_FINITE);
        }
        match &mut texels {
            Some(texels) => texels.append(column.data),
            None => texels = Some(column.data),
        }
    }
    let texels = Rc::new(texels.expect("a raster has a texel"));
    Ok(Raster::new(size, texels))
}

/// The texels at these places of the raster that the column has in this lane, or its value there for
/// each of them.
pub(super) fn texels_of(column: &Column, lane: usize, texels: Range<usize>) -> Column {
    let active = vec![true; texels.len()];
    match &column.data {
        Data::Raster(rasters) => Column::new(rasters[lane].texels.part(texels), active),
        _ => Column {
            active,
            ..column.over(&vec![lane; texels.len()])
        },
    }
}
