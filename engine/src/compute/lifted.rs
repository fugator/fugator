//! What is lifted over rasters (`67-rasters`, "Lifting"; `93-library-over-rasters`): an operator, a
//! `select`, a vector, a `hash` or `random` and the mean of an `xfade` compute for each texel of the
//! common size of their rasters, with the texel at the same place of each and with a value of the CPU
//! for every one (RASTER-30, RASTER-35, LIB-59, FADE-52). A `defop` does so in instances
//! (`compute/raster.rs`). Where a device computes the texels, all of them become kernels.

use std::ops::Range;

use super::cells::Key;
use super::held::Held;
use super::kernel::{Builder, NO_KERNEL};
use super::mixing::Way;
use super::raster::{AT_ONCE, InBlocks};
use super::{Walk, operators, reading};
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Extent, Raster};
use crate::identity::Maker;
use crate::kernel::Scalar;
use crate::library::{Head, Vector};
use crate::op::Op;

/// The reason to stop where rasters of two sizes meet and only the tick says so. The expression fails
/// then (RASTER-24), and no rule says what a program gives in which one does (box `failure` of
/// `50-fn`).
pub(super) const SIZES: &str = "sizes that differ in a tick";

/// What computes a texel from those of its arguments.
pub(super) enum Texel {
    Operator(Op),
    Select,
    Vector(Vector),
    /// This call of `hash`, `hash-float` or `random`.
    Made(Maker, Key),
    /// The mean of two values and more, each with what `lerp` gives to it against the mean of those before
    /// it; the first one has no share.
    Mean(Vec<f32>, Way),
    /// A `lerp` or `mix` in which methods of the program have a part.
    Mixed(Way),
}

impl Texel {
    /// Whether a method of the program computes something in it.
    fn has_a_method(&self) -> bool {
        match self {
            Texel::Mean(_, way) | Texel::Mixed(way) => !matches!(way, Way::Library),
            _ => false,
        }
    }
}

/// `lerp`, whose first two arguments are values of one type with `Lerp`.
pub(super) const LERP: Op = Op::Library(Head::Lerp);

impl Walk<'_, '_, '_> {
    /// A `select` over these arguments: over rasters one of its own (RASTER-35), over values on the GPU
    /// one of them.
    pub(super) fn compute_select(
        &mut self,
        instance: usize,
        args: &[usize; 3],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        if let Some(rasters) = self.over_rasters(&Texel::Select, (instance, args), &active)? {
            return Ok(rasters);
        }
        let args = args.map(|k| self.computed((instance, k)));
        Ok(selected(&args, &active))
    }

    /// The rasters that this gives over these expressions of an instance; none where none of them has one.
    pub(super) fn over_rasters(
        &mut self,
        of: &Texel,
        (instance, args): (usize, &[usize]),
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let columns = args.iter().map(|&k| self.computed((instance, k)));
        let mut data = columns.clone().map(|column| &column.data);
        if !data.any(|data| matches!(data, Data::Raster(_))) {
            return Ok(None);
        }
        let args: Vec<Column> = columns.cloned().collect();
        let args: Vec<&Column> = args.iter().collect();
        let mut rasters = vec![Raster::none(); active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            rasters[lane] = self.raster_over(of, &args, lane)?;
        }
        let rasters = Data::Raster(rasters);
        Ok(Some(Column::new(rasters, active.to_vec())))
    }

    /// The raster that this gives over what these columns have in this lane, one of them a raster.
    pub(super) fn raster_over(
        &mut self,
        of: &Texel,
        args: &[&Column],
        lane: usize,
    ) -> Result<Raster, &'static str> {
        let size = self.common_size(args.iter().copied(), lane)?;
        self.count(size)?;
        if self.turn.by.is_a_device() {
            let kernel = self.kernel_over(of, args, lane)?;
            return self.texels_of_the_device(&kernel, size);
        }
        if of.has_a_method() {
            // It is called in no instance for the texels, so only blocks can compute them.
            self.to_look_at.set(usize::MAX);
            let kernel = self.kernel_over(of, args, lane)?;
            return match self.texels_in_blocks(&kernel, size) {
                InBlocks::Computed(raster) => Ok(raster),
                _ => Err(NO_KERNEL),
            };
        }
        if self.comes_in_blocks(size) {
            self.to_look_at.set(self.parts_for(size));
            if let Ok(kernel) = self.kernel_over(of, args, lane)
                && let InBlocks::Computed(raster) = self.texels_in_blocks(&kernel, size)
            {
                return Ok(raster);
            }
        }
        let count = size.texels() as usize;
        let mut parts = Vec::new();
        for first in (0..count).step_by(AT_ONCE) {
            let part = first..count.min(first + AT_ONCE);
            let args = args.iter().map(|arg| texels_of(arg, lane, part.clone()));
            let args: Vec<Column> = args.collect();
            let column = self.texel(of, &args.iter().collect::<Vec<_>>(), part.len())?;
            if !column.is_finite() {
                return Err(NON_FINITE);
            }
            parts.push(column.data);
        }
        Raster::held(size, one_of(parts)).ok_or(NON_FINITE)
    }

    /// What this gives for so many texels, of which these are the arguments.
    fn texel(&self, of: &Texel, args: &[&Column], texels: usize) -> Result<Column, &'static str> {
        let active = vec![true; texels];
        Ok(match of {
            Texel::Operator(op) => operators::apply(*op, args, active),
            Texel::Select => selected(args, &active),
            Texel::Vector(of) => reading::vector(*of, args, active),
            Texel::Made(maker, at) => self.made(*at, *maker, args, active)?,
            Texel::Mixed(_) => unreachable!("only a kernel calls a method"),
            Texel::Mean(shares, _) => {
                let mut mean = args[0].clone();
                for (arg, &share) in args.iter().zip(shares).skip(1) {
                    let share = Column::new(Data::Float(vec![share; texels]), active.clone());
                    mean = operators::apply(LERP, &[&mean, arg, &share], active.clone());
                }
                mean
            }
        })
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
        // One from a cell keeps its size too: only that of the island changes it (RASTER-76).
        match rasters.iter().all(|other| other.size == size) {
            true => Ok(size),
            false => Err(SIZES),
        }
    }
}

impl Builder<'_, '_, '_, '_> {
    /// What this gives for a texel, whose arguments these are.
    pub(super) fn texel(&mut self, of: &Texel, args: &[Held]) -> Result<Held, &'static str> {
        match of {
            Texel::Operator(op) => self.operator(*op, args),
            Texel::Select => {
                let [condition, a, b] = args else {
                    unreachable!("a select has three arguments")
                };
                let condition = self.number(condition)?;
                self.either(condition, a, b)
            }
            Texel::Vector(of) => self.vector(*of, args.to_vec()),
            Texel::Made(maker, at) => {
                let before = self.walk.before_its_salts(*maker, *at)?;
                self.mixed_behind(before, *maker, args)
            }
            Texel::Mixed(way) => {
                let [a, b, share] = args else {
                    unreachable!("a lerp has three arguments")
                };
                self.mixed_by(way, [a, b], share)
            }
            Texel::Mean(shares, way) => {
                let mut mean = args[0].clone();
                for (arg, &share) in args.iter().zip(shares).skip(1) {
                    let share = self.outside(Scalar::Float(share))?;
                    mean = self.mixed_by(way, [&mean, arg], &share)?;
                }
                Ok(mean)
            }
        }
    }
}

/// One of two values by a condition, in each lane (RASTER-35).
fn selected(args: &[&Column], active: &[bool]) -> Column {
    let [condition, a, b] = args else {
        unreachable!("a select has three arguments")
    };
    let Data::Bool(condition) = &condition.data else {
        unreachable!("the checker gives the condition of a select the type Bool")
    };
    Column::select(condition, Some(a), Some(b), active)
}

/// The texels of a raster that was computed in these parts.
pub(super) fn one_of(mut parts: Vec<Data>) -> Data {
    match parts.len() {
        1 => parts.remove(0),
        _ => {
            let parts = parts.iter().map(|part| (part, 0, part.len()));
            Data::joined(&parts.collect::<Vec<_>>())
        }
    }
}

/// The texels at these places of the raster that the column has in this lane, or its value there for
/// each of them.
pub(super) fn texels_of(column: &Column, lane: usize, texels: Range<usize>) -> Column {
    let active = vec![true; texels.len()];
    match &column.data {
        Data::Raster(rasters) => Column::new(rasters[lane].texels().part(texels), active),
        _ => Column {
            active,
            ..column.over(&vec![lane; texels.len()])
        },
    }
}
