//! The vertices of a `draw` on a device (`77-draw`). Where its instances are the texels of a raster that lies there, the
//! device also computes what `:vertex` gives for each vertex of each of them (DRAW-26, DRAW-29), and that stays there: neither
//! the instances nor the corners of their triangles come to the CPU. It does so only where each step of the slot gives the bits
//! of the CPU, on a graphics card too.

use std::rc::Rc;

use super::fragment::is_made_of_numbers;
use super::kernel::Built;
use super::outside::Type;
use super::raster::MOST_TEXELS;
use super::{Task, Walk};
use crate::column::{Data, Extent, Function, LOST};
use crate::kernel::{Field, Refusal, Step};

/// What becomes of the slot.
pub(super) enum Corners {
    /// What it gives for the vertices of the first instance, then for those of the next, on the device.
    There(Data),
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    /// The CPU computes it.
    Here,
}

impl Walk<'_, '_, '_> {
    /// Lets the device compute this slot for each of these vertices of a mesh and each of these instances.
    pub(super) fn corners(
        &mut self,
        slot: Function,
        vertices: &Data,
        instances: &Data,
    ) -> Result<Corners, &'static str> {
        let sides = [vertices, instances].map(|of| u32::try_from(of.len()).unwrap_or(u32::MAX));
        let size = Extent::of(&sides);
        let slot = self.outside(slot)?;
        let built = self.built(|mut builder| {
            let mut given = Vec::new();
            for (of, direction) in [(vertices, 0), (instances, 1)] {
                let shape = builder.shape_of(of, Type::Unknown)?;
                let place = builder.push(Step::Place(Field::Px, direction))?;
                given.push(builder.element_at(&shape, place)?);
            }
            let body = builder.body(slot.clone(), given)?;
            let result = builder.result_of(body);
            builder.one_given_at(result, false)
        });
        let of = match built {
            Ok(Built::Kernel(of)) => of,
            Ok(Built::Needs(tasks)) => return Ok(Corners::Needs(tasks)),
            Err(_) => return Ok(Corners::Here),
        };
        let kernel = &of.ready.kernel;
        // A device only comes near to a sine, a card may be off by a last digit in a quotient or a root, and it cannot say why
        // there is no value where a vertex needs one.
        let is_the_same = !kernel.calls_near() && !kernel.divides();
        let is_the_same = is_the_same && is_made_of_numbers(&of.value);
        let can_lack = !kernel.asks().is_empty() || of.ready.readers.iter().any(|of| of.always);
        if !is_the_same || can_lack || size.texels() > MOST_TEXELS as u128 {
            return Ok(Corners::Here);
        }
        let lanes = size.texels() as usize;
        if of.ready.made.saturating_mul(lanes as u64) > self.steps_left_on_the_device() {
            return Ok(Corners::Here);
        }
        self.more_on_the_device(&of.ready, lanes)?;
        let texels = match self.of_the_device(&of.ready, size, true) {
            Ok(given) => given.texels,
            Err(Refusal::Lost(_)) => return Err(LOST),
            Err(_) => return Ok(Corners::Here),
        };
        let mut leaves = texels.into_iter().map(Data::computed).map(Rc::new);
        Ok(Corners::There(self.data_of(&of.value, &mut leaves, lanes)))
    }
}
