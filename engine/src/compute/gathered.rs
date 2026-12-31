//! What little the CPU needs of a raster that lies on a device, without all of its texels: what an aggregate gives over them
//! (RASTER-55), and the ones that a `texel` or a `sample` outside a GPU body reads.
//!
//! `sum` and `mean` add neighbours in pairs, step by step (COLL-52). So a pass in which each lane takes sixteen texels that lie
//! side by side does four of these steps, and the next pass goes on with what the lanes give. The last few numbers come to the
//! CPU, which takes the steps that are left. Each step gives the bits of the CPU, as every step of a kernel.

use std::sync::Arc;

use super::Walk;
use super::held::{Held, What};
use super::kernel::{Builder, OfATexel};
use super::outside::Shape;
use super::raster::LARGE;
use crate::collection::Operation;
use crate::column::{Data, Extent, LOST, Raster};
use crate::kernel::{Field, Refusal, Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::reading::Reading;

/// How many texels a lane takes: a power of two, so that the pairs are those of COLL-52.
const TOGETHER: usize = 16;
/// So many numbers come to the CPU as soon as one, and it needs no pass for them.
const FEW: usize = 256;
/// From so many texels on it is worth to ask the device for less than all: each pass has a price of its own, about that of
/// these texels.
const MUCH: usize = 1 << 16;
/// A device takes no longer row.
const LONGEST: usize = 1 << 23;

impl Walk<'_, '_, '_> {
    /// Few values on the device over which this aggregate gives the same as over all texels of this raster, which lie there, or
    /// the sum of which is theirs; none where the CPU takes all.
    pub(super) fn gathered(
        &self,
        of: Operation,
        raster: &Raster,
    ) -> Result<Option<Data>, &'static str> {
        let texels = raster.texels();
        if of == Operation::Count || !self.is_gathered(texels) {
            return Ok(None);
        }
        // As a list they stand in one row (RASTER-55).
        let row = match u32::try_from(texels.len()) {
            Ok(row) if texels.len() <= LONGEST => {
                Raster::new(Extent::of(&[row, 1]), Arc::new(texels.clone()))
            }
            _ => raster.clone(),
        };
        let mut left = self.fewer(of, row.size, |builder| {
            let image = builder.image(row.clone())?;
            Ok(builder.shape_of_image(image))
        })?;
        while let Some(all) = &left
            && all.len() > FEW
        {
            // They are no texels any more: a sum of colours is not in the format of a raster (RASTER-51).
            let shape =
                |builder: &mut Builder<'_, '_, '_, '_>| builder.shape_of_a_whole(all).map(Arc::new);
            let row = u32::try_from(all.len()).expect("a device has given them in one row");
            let Some(fewer) = self.fewer(of, Extent::of(&[row, 1]), shape)? else {
                break;
            };
            left = Some(fewer);
        }
        Ok(left)
    }

    /// Whether the device takes the texels of this raster together, and not the CPU.
    pub(super) fn is_gathered(&self, texels: &Data) -> bool {
        texels.len() >= MUCH && self.turn.by.is_a_device() && texels.is_away()
    }

    /// What each lane of a pass gives for those that it takes of the values of this shape, which lie in this size; none where
    /// the device cannot.
    fn fewer(
        &self,
        of: Operation,
        size: Extent,
        shape: impl Fn(&mut Builder<'_, '_, '_, '_>) -> Result<Arc<Shape>, &'static str>,
    ) -> Result<Option<Data>, &'static str> {
        let Ok(count) = i32::try_from(size.texels()) else {
            return Ok(None);
        };
        let lanes = (count as usize).div_ceil(TOGETHER);
        self.given_there(lanes, true, |builder| {
            let shape = shape(builder)?;
            let count = builder.outside(Scalar::Int(count))?;
            let count = builder.number(&count)?;
            let lane = builder.push(Step::Place(Field::Px, 0))?;
            let together = builder.int(TOGETHER)?;
            let first = builder.push(Step::Call(Op::Multiply, vec![lane, together]))?;
            let mut values = Vec::new();
            for k in 0..TOGETHER {
                let k = builder.int(k)?;
                let place = builder.push(Step::Call(Op::Add, vec![first, k]))?;
                let is_there = builder.push(Step::Call(Op::Less, vec![place, count]))?;
                let at = builder.sides_of(place, &size)?;
                values.push((builder.element_in(&shape, &at)?, is_there));
            }
            while values.len() > 1 {
                let pairs = values.chunks(2).map(|pair| {
                    let [(a, is_there), (b, is_b_there)] = pair else {
                        unreachable!("their number is a power of two");
                    };
                    Ok((builder.gathered((of, *is_b_there), a, b)?, *is_there))
                });
                values = pairs.collect::<Result<_, _>>()?;
            }
            Ok(values.remove(0).0)
        })
    }

    /// What a `texel` or a `sample` reads of a raster on a device at some places, in each lane of these, where that stays or comes
    /// at once; none where the CPU reads it.
    pub(super) fn some_texels(
        &self,
        raster: &Raster,
        place: &[Data],
        how: Reading,
        stays: bool,
    ) -> Result<Option<Data>, &'static str> {
        let lanes = place[0].len();
        let is_worth_it = raster.texels().len() >= MUCH && lanes <= FEW;
        if !is_worth_it || !self.turn.by.is_a_device() || !raster.texels().gives_some() {
            return Ok(None);
        }
        self.given_there(lanes, stays, |builder| {
            let image = builder.image(raster.clone())?;
            let shape = builder.shape_of_image(image);
            let place = place.iter().map(|of| {
                let row = builder.row(of.clone())?;
                builder.push(Step::Texel(row))
            });
            let place = place.collect::<Result<Vec<_>, _>>()?;
            builder.read_at(&shape, None, &place, how)
        })
    }

    /// What this gives in so many lanes on the device, where that stays or comes at once; none where the device cannot.
    fn given_there(
        &self,
        lanes: usize,
        stays: bool,
        gives: impl Fn(&mut Builder<'_, '_, '_, '_>) -> Result<Held, &'static str>,
    ) -> Result<Option<Data>, &'static str> {
        let built = self.built(|mut builder| {
            let held = gives(&mut builder)?;
            builder.that_gives(held)
        });
        match (built, u32::try_from(lanes)) {
            (Ok(of), Ok(row)) => self.if_the_device_can(&of, Extent::of(&[row, 1]), stays),
            _ => Ok(None),
        }
    }

    /// What the device gives with this kernel for each texel of this size, where that stays or comes at once; none where it
    /// cannot, or where the kernel makes too many steps.
    pub(super) fn if_the_device_can(
        &self,
        of: &OfATexel,
        size: Extent,
        stays: bool,
    ) -> Result<Option<Data>, &'static str> {
        let texels = usize::try_from(size.texels()).map_err(|_| LARGE)?;
        if of.ready.made.saturating_mul(texels as u64) > self.steps_left_on_the_device() {
            return Ok(None);
        }
        self.more_on_the_device(&of.ready, texels)?;
        match self.of_the_device(&of.ready, size, stays) {
            Ok(given) => {
                let mut leaves = given.texels.into_iter().map(Data::computed).map(Arc::new);
                Ok(Some(self.data_of(&of.value, &mut leaves, texels)))
            }
            Err(Refusal::Lost(_)) => Err(LOST),
            Err(_) => Ok(None),
        }
    }
}

impl Builder<'_, '_, '_, '_> {
    /// Where the texel lies in a raster of this size that is the one at this place in a row of all, row by row.
    fn sides_of(&mut self, place: usize, size: &Extent) -> Result<Vec<usize>, &'static str> {
        let sides = size.sides();
        let (_, before) = sides.split_last().expect("it has some");
        let (mut at, mut rest) = (Vec::new(), place);
        // In one row there is nothing to divide.
        if sides[1..].iter().all(|&side| side == 1) {
            at.push(rest);
            rest = self.int(0)?;
            at.resize(sides.len(), rest);
            return Ok(at);
        }
        for &side in before {
            let side = self.int(side as usize)?;
            at.push(self.push(Step::Call(Op::Modulo, vec![rest, side]))?);
            rest = self.push(Step::Call(Op::Divide, vec![rest, side]))?;
        }
        at.push(rest);
        Ok(at)
    }

    /// What an aggregate makes of two neighbours, component by component (COLL-71), or the first one where there is no second.
    fn gathered(
        &mut self,
        (of, is_there): (Operation, usize),
        a: &Held,
        b: &Held,
    ) -> Result<Held, &'static str> {
        if let (What::Record(a), What::Record(b)) = (&a.what, &b.what) {
            let fields = a.fields.iter().zip(b.fields.iter());
            let fields = fields.map(|(a, b)| self.gathered((of, is_there), a, b));
            let fields = fields.collect::<Result<_, _>>()?;
            return self.record(Arc::clone(&a.names), fields);
        }
        let [a, b] = [self.number(a)?, self.number(b)?];
        let op = match of {
            Operation::Sum | Operation::Mean => Op::Add,
            Operation::MinOf => Op::Library(Head::Min),
            Operation::MaxOf => Op::Library(Head::Max),
            Operation::Any => Op::Library(Head::Or),
            Operation::All => Op::Library(Head::And),
            _ => unreachable!("it is an aggregate over the texels"),
        };
        let both = self.push(Step::Call(op, vec![a, b]))?;
        self.push(Step::If(is_there, both, a)).map(Held::of_step)
    }
}
