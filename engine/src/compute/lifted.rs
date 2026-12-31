//! What is lifted over rasters (`67-rasters`, "Lifting"; `93-library-over-rasters`): an operator, a
//! `select`, a vector, a `hash` or `random`, `paper-grain` and the mean of an `xfade` compute for each texel of the
//! common size of their rasters, with the texel at the same place of each and with a value of the CPU
//! for every one (RASTER-30, RASTER-35, LIB-59, FADE-52). A `defop` does so in instances
//! (`compute/raster.rs`). Where a device computes the texels, all of them become kernels.

use std::ops::Range;
use std::sync::Arc;

use super::cells::Key;
use super::held::{Agree, Held};
use super::kernel::Builder;
use super::mixing::Way;
use super::operators;
use super::raster::{AT_ONCE, InBlocks};
use super::{Walk, grain, reading};
use crate::Lack;
use crate::column::{Column, Counts, Data, Extent, Mask, Raster};
use crate::identity::Maker;
use crate::kernel::Scalar;
use crate::library::{Head, Vector};
use crate::op::Op;
use crate::row::Row;

/// What computes a texel from those of its arguments.
pub(super) enum Texel {
    Operator(Op),
    Select,
    Vector(Vector),
    /// This call of `hash`, `hash-float` or `random`.
    Made(Maker, Key),
    /// `paper-grain`: where the noise of the texels lies, in each column of the picture and in each row.
    Grain([Raster; 2]),
    /// The mean of two values and more, each with what `lerp` gives to it against the mean of those before
    /// it; the first one has no share.
    Mean(Vec<f32>, Way),
    /// A `lerp` or `mix` in which methods of the program have a part.
    Mixed(Way),
    /// What a `smooth` gives for its value before, the new one and how far it goes there.
    Smoothed(Way),
    /// The second of three values where it is the first one bit for bit, and else the third one.
    ThereOr,
}

/// An operator over whole rasters whose kernel can stay: it hangs only on what its arguments are.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lifted {
    Operator(Op),
    Vector(Vector),
    Select,
    Mixed,
    Smoothed,
    ThereOr,
}

impl Texel {
    /// What of it a kernel hangs on that stays from tick to tick; none where it can be another one in the next.
    pub(super) fn can_stay(&self) -> Option<Lifted> {
        Some(match self {
            Texel::Operator(op) => Lifted::Operator(*op),
            Texel::Vector(of) => Lifted::Vector(*of),
            Texel::Select => Lifted::Select,
            Texel::Mixed(Way::Library) => Lifted::Mixed,
            Texel::Smoothed(Way::Library) => Lifted::Smoothed,
            Texel::ThereOr => Lifted::ThereOr,
            Texel::Mixed(_)
            | Texel::Smoothed(_)
            | Texel::Mean(..)
            | Texel::Made(..)
            | Texel::Grain(_) => return None,
        })
    }
}

/// `lerp`, whose first two arguments are values of one type with `Lerp`.
pub(super) const LERP: Op = Op::Library(Head::Lerp);

impl Walk<'_, '_, '_> {
    /// A `select` over these arguments: over rasters one of its own (RASTER-35), over values on the GPU
    /// one of them.
    pub(super) fn compute_select(
        &mut self,
        at: Key,
        args: &[usize; 3],
        active: Mask,
    ) -> Result<Column, &'static str> {
        if let Some(rasters) = self.over_rasters(&Texel::Select, (at, args), &active)? {
            return Ok(rasters);
        }
        let args = args.map(|k| self.computed((at.0, k)));
        Ok(selected(&args, &active))
    }

    /// The rasters that this node gives, which has these arguments; none where none of them has one.
    pub(super) fn over_rasters(
        &mut self,
        of: &Texel,
        (at, args): (Key, &[usize]),
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let columns = args.iter().map(|&k| self.computed((at.0, k)));
        let mut data = columns.clone().map(|column| &column.data);
        if !data.any(|data| matches!(data, Data::Raster(_))) {
            return Ok(None);
        }
        let args: Vec<Column> = columns.cloned().collect();
        let args: Vec<&Column> = args.iter().collect();
        let mut rasters = vec![Raster::none(); active.len()];
        let fits = self.of_one_size(&args, active);
        for lane in (0..active.len()).filter(|&lane| fits[lane]) {
            rasters[lane] = match self.turn.by.is_a_device() {
                true => {
                    let size = common_size(&args, lane);
                    self.count(size)?;
                    let kernel = self.kernel_over(of, Some(at.1), &args, lane)?;
                    self.raster_of_the_device((at, lane), kernel, size)?
                }
                false => self.raster_over(of, None, &args, lane)?,
            };
        }
        let rasters = Data::Raster(rasters);
        Ok(Some(Column::new(rasters, active.to_vec())))
    }

    /// The raster that this gives over what these columns have in this lane, one of them a raster, and all of one size. The
    /// node is given whose kernel it is, where it has no other one.
    pub(super) fn raster_over(
        &mut self,
        of: &Texel,
        node: Option<usize>,
        args: &[&Column],
        lane: usize,
    ) -> Result<Raster, &'static str> {
        let size = common_size(args, lane);
        self.count(size)?;
        if self.turn.by.is_a_device() {
            let kernel = self.kernel_over(of, node, args, lane)?;
            return self.texels_of_the_device(&kernel, size);
        }
        if let Some(raster) = self.in_blocks_over(of, args, lane, size)? {
            return Ok(raster);
        }
        let count = size.texels() as usize;
        let mut parts = Vec::new();
        for first in (0..count).step_by(AT_ONCE) {
            let part = first..count.min(first + AT_ONCE);
            let args = args.iter().map(|arg| texels_of(arg, lane, part.clone()));
            let args: Vec<Column> = args.collect();
            let texels = part.len();
            let column = self.texel(of, &args.iter().collect::<Vec<_>>(), part)?;
            self.more_texels(column.data.size(), texels)?;
            parts.push(column.data);
        }
        Ok(Raster::held(size, one_of(parts)))
    }

    /// The same raster from the blocks, where one of its size comes from them and they can compute it.
    pub(super) fn in_blocks_over(
        &mut self,
        of: &Texel,
        args: &[&Column],
        lane: usize,
        size: Extent,
    ) -> Result<Option<Raster>, &'static str> {
        if !self.comes_in_blocks(size) {
            return Ok(None);
        }
        self.to_look_at.set(self.parts_for(size));
        let Ok(kernel) = self.kernel_over(of, None, args, lane) else {
            return Ok(None);
        };
        Ok(match self.counted_in_blocks(&kernel, size)? {
            InBlocks::Computed(texels) => Some(Raster::new(size, Arc::new(texels))),
            _ => None,
        })
    }

    /// What this gives for these texels, of which these are the arguments. No method of the program has a part in
    /// it: with one the lanes of a call are the texels (`compute/mixing.rs`).
    fn texel(
        &self,
        of: &Texel,
        args: &[&Column],
        texels: Range<usize>,
    ) -> Result<Column, &'static str> {
        let active: Mask = vec![true; texels.len()].into();
        Ok(match of {
            Texel::Operator(op) => operators::apply(*op, args, active),
            Texel::Select => selected(args, &active),
            Texel::Vector(of) => reading::vector(*of, args, active),
            Texel::Made(maker, at) => self.made(*at, *maker, args, active)?,
            Texel::Grain(places) => grain::over_lanes(args, grain::noises(places, texels)),
            Texel::Mixed(_) => unreachable!("a method has a part in it"),
            Texel::Mean(shares, _) => {
                let mut mean = args[0].clone();
                for (arg, &share) in args.iter().zip(shares).skip(1) {
                    let share =
                        Column::new(Data::Float(Row::all(share, texels.len())), active.clone());
                    mean = operators::apply(LERP, &[&mean, arg, &share], active.clone());
                }
                mean
            }
            Texel::Smoothed(_) => smoothed(args, active),
            Texel::ThereOr => {
                let [before, value, made] = args else {
                    unreachable!("it has three arguments")
                };
                let is_there = same_lanes(&before.data, &value.data, &active);
                Column::new(Data::select(&is_there, &value.data, &made.data), active)
            }
        })
    }

    /// The lanes of `active` in which the rasters among these arguments have one size. In the others the expression that
    /// is computed just now has no value (RASTER-24).
    pub(super) fn of_one_size(&mut self, args: &[&Column], active: &[bool]) -> Vec<bool> {
        let fits = |lane: usize| {
            let mut sizes = sizes_of(args, lane);
            let first = sizes.next();
            active[lane] && sizes.all(|size| Some(size) == first)
        };
        let fits: Vec<bool> = (0..active.len()).map(fits).collect();
        if fits != active {
            let why = (0..active.len()).map(|lane| active[lane] && !fits[lane]);
            self.fails_so(why.map(|fails| fails.then(|| Lack::of("size"))).collect());
        }
        fits
    }
}

/// The sizes of the rasters among these arguments in this lane. One from a cell keeps its size too: only that of the
/// island changes it (RASTER-76).
fn sizes_of(args: &[&Column], lane: usize) -> impl Iterator<Item = Extent> {
    args.iter().filter_map(move |column| match &column.data {
        Data::Raster(rasters) if column.active[lane] => Some(rasters[lane].size),
        _ => None,
    })
}

/// The size of a raster over these arguments in this lane, of which one is a raster and all that are have one size.
pub(super) fn common_size(args: &[&Column], lane: usize) -> Extent {
    let size = sizes_of(args, lane).next();
    size.expect("one of them is a raster")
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
                let before = self.walk.now().before_its_salts(*maker, *at)?;
                let before = before.map(|before| self.outside(Scalar::Int(before.int())));
                self.mixed_behind(before.transpose()?, *maker, args)
            }
            Texel::Grain(places) => self.grained(args, places),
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
            Texel::Smoothed(way) => {
                let is_there = self.agree(&args[0], &args[1], Agree::Bits)?;
                let mixed = self.mixed_by(way, [&args[0], &args[1]], &args[2])?;
                self.either(is_there, &args[1], &mixed)
            }
            Texel::ThereOr => {
                let is_there = self.agree(&args[0], &args[1], Agree::Bits)?;
                self.either(is_there, &args[1], &args[2])
            }
        }
    }
}

/// `lerp` over these three, and the second one where that is the first bit for bit (STATE-27).
pub(super) fn smoothed(args: &[&Column], active: Mask) -> Column {
    let is_there = same_lanes(&args[0].data, &args[1].data, &active);
    let lerped = operators::apply(LERP, args, active);
    Column {
        data: Data::select(&is_there, &args[1].data, &lerped.data),
        ..lerped
    }
}

/// In which of these lanes the two have the same value bit for bit.
pub(super) fn same_lanes(a: &Data, b: &Data, lanes: &[bool]) -> Row<bool> {
    like_lanes(a, b, lanes, Counts::Bits, &mut { usize::MAX }).into()
}

/// In which of these lanes the two are the same ([`Data::same`]).
pub(super) fn like_lanes(
    a: &Data,
    b: &Data,
    lanes: &[bool],
    what: Counts,
    left: &mut usize,
) -> Vec<bool> {
    let on: Vec<usize> = (0..lanes.len()).filter(|&lane| lanes[lane]).collect();
    let pairs: Vec<[usize; 2]> = on.iter().map(|&lane| [lane, lane]).collect();
    let mut same = vec![false; lanes.len()];
    for (&lane, is_same) in on.iter().zip(a.same(b, &pairs, what, left)) {
        same[lane] = is_same;
    }
    same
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
    let active: Mask = vec![true; texels.len()].into();
    match &column.data {
        Data::Raster(rasters) => Column::new(rasters[lane].texels().part(texels), active),
        _ => Column {
            active,
            ..column.over(&vec![lane; texels.len()])
        },
    }
}
